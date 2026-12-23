//! The airship family's guards (#1657): the fleet's set for a ship of the
//! air - one machine at every blueprint extreme, the sanitiser round trip, a
//! third of the record budget, determinism, the gate - and the ones a hull
//! of revolution adds: her box holds her airscrews' whole discs and she is
//! centred in it, her airscrews turn opposite ways in pairs and clear her
//! hull, her hull's spline never loops past its stations, and every lit part
//! she draws shows. Every one sweeps EVERY type, each held to its own hull;
//! a type's own guards live beside it (the Zeppelin's in `zeppelin`).

use std::sync::LazyLock;

use bevy::math::{Affine3A, Quat, Vec3};

use super::super::CRAFT_RECORD_SHARE;
use super::super::common::{first_difference, sight, touch};
use super::*;
use crate::pds::SpinTerm;
use crate::seeded_defaults::{ChassisFamily, OrnatenessTier, VehicleBlueprint, WearTier};

/// The airship seeds under `n`.
fn airship_seeds(n: u64) -> impl Iterator<Item = u64> {
    (0..n).filter(|&s| ChassisFamily::for_seed(s) == ChassisFamily::Airship)
}

fn an_airship_seed() -> u64 {
    airship_seeds(600).next().expect("some seed is an airship")
}

/// The blueprints a guard sweeps: every clamp corner, and the nominal -
/// proportion B, the ship the owner saw.
fn blueprints() -> Vec<AirshipBlueprint> {
    let mut out = AirshipBlueprint::corners();
    out.push(AirshipBlueprint::NOMINAL);
    out
}

/// One airship a guard sweeps: her type, the built tree (her own frame), its
/// plan, its ornateness and a label for the failure.
#[derive(Clone)]
struct Drawn {
    craft: AirshipType,
    built: Generator,
    plan: HullPlan,
    ornateness: OrnatenessTier,
    what: String,
}

/// Every airship the family can draw: every type, at those blueprints, on
/// every ornateness-by-wear pair - and each blueprint of each type dressed for
/// another theme and another errand, so that the sweep goes round them all
/// ([`every_dress`] asks for every one of those of every type).
fn every_drawn() -> Vec<Drawn> {
    static BUILT: LazyLock<Vec<Drawn>> = LazyLock::new(|| {
        let mut ctx = PartCtx::for_seed(an_airship_seed());
        // A stride that shares no factor with their number meets all of them.
        let mut kits = SkyKit::every().into_iter().cycle().step_by(7);
        let mut out = Vec::new();
        for t in AirshipType::ALL {
            for bp in blueprints() {
                let plan = craft(t).plan(&bp);
                let kit = kits.next().expect("a cycle has no end");
                for o in OrnatenessTier::ALL {
                    for w in WearTier::ALL {
                        (ctx.ornateness, ctx.wear) = (o, w);
                        out.push(Drawn {
                            craft: t,
                            built: craft(t).build(&ctx, &kit, &plan),
                            plan,
                            ornateness: o,
                            what: format!(
                                "a {} m {}, fineness {}, {} / {}, {:?} on {:?}",
                                bp.length,
                                t.label(),
                                bp.fineness,
                                o.label(),
                                w.label(),
                                kit.style,
                                kit.errand,
                            ),
                        });
                    }
                }
            }
        }
        out
    });
    BUILT.clone()
}

/// Every type at the nominal blueprint in every theme's dress on every
/// errand, on her fullest ladder and most mended: what [`every_drawn`] only
/// goes round. The floater's bell is marked by her seed and not by a theme,
/// so she comes in each of her four skins (`floater::life::Skin`).
fn every_dress() -> Vec<Drawn> {
    static BUILT: LazyLock<Vec<Drawn>> = LazyLock::new(|| {
        let mut ctx = PartCtx::for_seed(an_airship_seed());
        (ctx.ornateness, ctx.wear) = (OrnatenessTier::Ornate, WearTier::Battered);
        let mut out = Vec::new();
        for (i, t) in (0..4).flat_map(|i| AirshipType::ALL.map(|t| (i, t))) {
            if i > 0 && t != AirshipType::Floater {
                continue;
            }
            ctx.seed = 7 * i;
            let plan = craft(t).plan(&AirshipBlueprint::NOMINAL);
            for kit in SkyKit::every() {
                out.push(Drawn {
                    craft: t,
                    built: craft(t).build(&ctx, &kit, &plan),
                    plan,
                    ornateness: ctx.ornateness,
                    what: format!(
                        "a nominal {}, {:?} on {:?}",
                        t.label(),
                        kit.style,
                        kit.errand
                    ),
                });
            }
        }
        out
    });
    BUILT.clone()
}

/// Every node in `root` that turns, with its world transform (her own
/// frame).
fn spinning(root: &Generator) -> Vec<(&Generator, Affine3A)> {
    fn walk<'a>(g: &'a Generator, parent: Affine3A, out: &mut Vec<(&'a Generator, Affine3A)>) {
        let t = &g.transform;
        let here = parent
            * Affine3A::from_scale_rotation_translation(
                Vec3::from(t.scale.0),
                Quat::from_array(t.rotation.0).normalize(),
                Vec3::from(t.translation.0),
            );
        if g.spin.is_some() {
            out.push((g, here));
        }
        for c in &g.children {
            walk(c, here, out);
        }
    }
    let mut out = Vec::new();
    walk(root, Affine3A::IDENTITY, &mut out);
    out
}

/// Every airship seed draws an airship, and draws ITS OWN type - and every
/// type is picked by some seed under 600, so the fleet the owner meets holds
/// all of them. The craft axis answers for her too, as it does for every
/// other vehicle family since #1657.
#[test]
fn every_airship_seed_draws_her_own_type() {
    let mut total = 0;
    let mut picked: Vec<AirshipType> = Vec::new();
    for s in airship_seeds(600) {
        let t = AirshipType::for_seed(s);
        if !picked.contains(&t) {
            picked.push(t);
        }
        assert_eq!(
            crate::seeded_defaults::CraftType::for_seed(s),
            Some(crate::seeded_defaults::CraftType::Airship(t)),
            "seed {s}: the craft axis disagrees with the type pick"
        );
        let (_, plan, _) = drawn_for(s, None).expect("an airship seed draws a ship");
        assert!(plan.length() > 0.5, "seed {s}: degenerate hull");
        total += 1;
    }
    assert!(total > 50, "too few airships sampled: {total}");
    for t in AirshipType::ALL {
        assert!(picked.contains(&t), "no airship seed under 600 is {t:?}");
    }
}

/// She is one machine at every blueprint extreme and on every tier: every
/// part meets another, so nothing floats (#1364's rule, asked by
/// arithmetic). Read after a JSON round trip, as a peer reads her.
#[test]
fn an_airship_is_one_machine_at_every_blueprint_extreme() {
    for Drawn { built, what, .. } in every_drawn() {
        let json = serde_json::to_string(&built).expect("an airship serializes");
        let saved: Generator = serde_json::from_str(&json).expect("and reads back");
        touch::assert_one_machine(&saved, &what);
    }
}

/// And in every theme's dress on every errand: nothing painted, hung or
/// stowed floats. A drawing is read piece by piece, so this is also where a
/// grammar that does not parse is met.
#[test]
fn an_airship_is_one_machine_in_every_dress() {
    let mut seen: Vec<(AirshipType, Generator)> = Vec::new();
    for Drawn {
        craft: t,
        built,
        what,
        ..
    } in every_dress()
    {
        // Two themes of one mood may wear the same.
        if !seen.iter().any(|(u, other)| *u == t && *other == built) {
            touch::assert_one_machine(&built, &what);
            seen.push((t, built));
        }
    }
}

/// Prints every part that hangs loose on any type, dress or corner: the
/// guards stop at the first.
#[test]
#[ignore]
fn probe_what_hangs_loose_on_an_airship() {
    let only = std::env::var("CRAFT").unwrap_or_default();
    for Drawn {
        craft: t,
        built,
        what,
        ..
    } in every_drawn().into_iter().chain(every_dress())
    {
        if !only.is_empty() && t.slug() != only {
            continue;
        }
        for (name, at, size) in touch::astray(&built) {
            println!("LOOSE {what}: {name} at {at:.3} size {size:.3}");
        }
    }
}

/// The sanitiser rewrites nothing she is drawn with, at any blueprint
/// extreme or tier nor in any dress (#1359 rule 8): a peer draws exactly what
/// was built, and no drawing has outgrown the grammar it is written in.
#[test]
fn an_airship_survives_sanitize_unchanged_at_her_blueprint_extremes() {
    use crate::pds::sanitize_avatar_visuals;
    let mut n = 0;
    for Drawn { built, what, .. } in every_drawn().into_iter().chain(every_dress()) {
        let mut sanitized = built.clone();
        sanitize_avatar_visuals(&mut sanitized);
        if let Some(where_) = first_difference(&built, &sanitized, "0") {
            panic!("{what} was rewritten by the sanitiser at {where_}");
        }
        n += 1;
    }
    assert_eq!(
        n,
        AirshipType::ALL.len() * 5 * 3 * 3 + every_dress().len(),
        "the sweep lost a combination"
    );
}

/// Building the same seed twice gives the same tree, bit for bit.
#[test]
fn a_seeded_airship_builds_deterministically() {
    for s in airship_seeds(300) {
        assert_eq!(
            build(s, None),
            build(s, None),
            "seed {s} is not deterministic"
        );
    }
}

/// Her box holds everything she draws, her airscrews' discs swept whole, and
/// is no bigger; and she is posed centred in it - nose to tail, side to side
/// and keel to crown - so avian, which centres a collider on its body, holds
/// her where she is drawn, and a landed ship rests on her lowest point
/// (#1612). Read through the seeded record, as the game builds it.
#[test]
fn her_box_holds_her_and_she_is_centred_in_it() {
    let mut checked = 0;
    for s in airship_seeds(400) {
        let (body, loco) = super::super::build_for_seed(s);
        let crate::pds::LocomotionConfig::Helicopter(p) = &loco else {
            panic!("airship seed {s} is not on the helicopter preset");
        };
        let half = Vec3::from(p.chassis_half_extents.0);
        let root = body.visuals().expect("an airship draws a tree");
        // Her travel pose's yaw and drop, then her aura's emitter, which is
        // no part of her: what is left is the ship.
        let mut ship = root.clone();
        ship.children
            .retain(|c| !matches!(c.kind, crate::pds::GeneratorKind::ParticleSystem { .. }));
        let b = swept_bounds(&ship);
        for (axis, (lo, hi)) in [(b.min.x, b.max.x), (b.min.y, b.max.y), (b.min.z, b.max.z)]
            .into_iter()
            .enumerate()
        {
            // A ten-thousandth and a hair: the wire's grid, which the box is
            // written on, and the travel yaw's rounding.
            assert!(
                (lo + half[axis]).abs() < 5e-4 && (hi - half[axis]).abs() < 5e-4,
                "airship seed {s}, axis {axis}: draws {lo:.4}..{hi:.4} in a box of +-{:.4}",
                half[axis]
            );
        }
        checked += 1;
    }
    assert!(checked > 50, "only {checked} airship seeds under 400");
}

/// Only the floater moves on the clock but by turning all the way round
/// (#1944): no other type's part slides, swells or swings, so the arms of
/// [`swept_bounds`] that read a slide's travel, a swell's reach and a
/// swing's arc are idle for every other type, and her box is the box it
/// was before the floater's pulse. Her own pulse is on every tier.
#[test]
fn only_the_floater_slides_swells_or_swings_on_the_clock() {
    fn moves_on_the_clock(g: &Generator) -> bool {
        let swings = g.spin.as_ref().is_some_and(|s| {
            s.terms
                .iter()
                .any(|t| matches!(t, SpinTerm::Swing { .. } | SpinTerm::Wobble { .. }))
        });
        swings
            || g.slide.is_some()
            || g.swell.is_some()
            || g.children.iter().any(moves_on_the_clock)
    }
    for Drawn {
        craft: t,
        built,
        what,
        ..
    } in every_drawn()
    {
        assert_eq!(
            moves_on_the_clock(&built),
            t == AirshipType::Floater,
            "{what}"
        );
    }
}

/// Her airscrews and fans turn opposite ways in pairs - a ship's engines are
/// handed, so she does not yaw on her own torque: each one off her
/// centreline has a twin at its mirror image turning the other way, and one
/// ON it (an ornate Zeppelin's keel engine, the steam dirigible's pusher) has
/// none to answer - and each one's whole disc turns clear of her hull,
/// measured from the axis of whichever of her lobes it is nearest (the
/// hybrid has two), at every blueprint extreme and on every tier. A hub that
/// only swings - a floater's tentacle - is no airscrew. And every tier turns
/// at least her type's engines (`engines`).
#[test]
fn her_airscrews_counter_rotate_and_turn_clear_of_her_hull() {
    for Drawn {
        craft: t,
        built,
        plan,
        what,
        ..
    } in every_drawn()
    {
        let mut turns: Vec<(Vec3, f32)> = Vec::new();
        for (hub, world) in spinning(&built) {
            let spin = hub.spin.as_ref().expect("a spinning hub");
            if !spin.terms.iter().any(turns_all_the_way_round) {
                continue;
            }
            let rate = spin
                .terms
                .iter()
                .map(|t| match t {
                    SpinTerm::Constant { rate } => rate.0,
                    _ => 0.0,
                })
                .sum::<f32>();
            // Her airscrews turn about the travel axis, ahead or astern.
            let axis = world.transform_vector3(Vec3::from(spin.axis.0)).normalize();
            assert!(
                axis.z.abs() > 0.999,
                "{what}: an airscrew turns about {axis:?}, not along her"
            );
            turns.push((world.transform_point3(Vec3::ZERO), rate * axis.z));
            // Its disc: the furthest any blade reaches from the hub, in the
            // hub's plane, against the hull's skin at the hub's station.
            let centre = world.transform_point3(Vec3::ZERO);
            let reach = hub
                .children
                .iter()
                // A drawing on it is no blade, and has no outline.
                .filter(|c| !matches!(c.kind, GeneratorKind::Shape { .. }))
                .flat_map(|c| {
                    let t = &c.transform;
                    let local = Affine3A::from_scale_rotation_translation(
                        Vec3::from(t.scale.0),
                        Quat::from_array(t.rotation.0).normalize(),
                        Vec3::from(t.translation.0),
                    );
                    crate::world_builder::primitive_outline(&c.kind)
                        .into_iter()
                        .map(move |p| local.transform_point3(p))
                })
                .map(|p| p.truncate().length())
                .fold(0.0f32, f32::max);
            let skin = plan.radius(plan.x(centre.z));
            let clearance = craft(t)
                .lobes(&plan, plan.x(centre.z))
                .into_iter()
                .map(|[x, y]| (centre.truncate() - bevy::math::Vec2::new(x, y)).length())
                .fold(f32::MAX, f32::min)
                - reach
                - skin;
            assert!(
                clearance > 0.01,
                "{what}: an airscrew at {centre:?} turns {clearance:.3} m off her hull"
            );
        }
        assert!(
            turns.len() >= engines(t),
            "{what}: {} airscrews, where her type turns at least {}",
            turns.len(),
            engines(t)
        );
        for &(at, turn) in &turns {
            if at.x.abs() < 1e-3 {
                continue;
            }
            let mirror = Vec3::new(-at.x, at.y, at.z);
            let twin = turns
                .iter()
                .find(|(other, _)| other.distance(mirror) < 1e-3)
                .unwrap_or_else(|| panic!("{what}: the airscrew at {at:?} has no twin"));
            assert!(
                (twin.1 + turn).abs() < 1e-3 && turn != 0.0,
                "{what}: the airscrews at {at:?} and its mirror turn {turn} and {}",
                twin.1
            );
        }
    }
}

/// How many airscrews and fans a type turns on every tier: her engines,
/// which no tier takes away. An ornate Zeppelin adds a fifth on her keel;
/// the three that go with the wind turn none.
fn engines(t: AirshipType) -> usize {
    match t {
        AirshipType::Zeppelin | AirshipType::Hybrid => 4,
        AirshipType::Blimp => 2,
        AirshipType::SteamDirigible => 1,
        AirshipType::SkyGalleon | AirshipType::HotAirBalloon | AirshipType::Floater => 0,
    }
}

/// Her hull's sweep never loops past its own stations: a uniform
/// Catmull-Rom through stations bunched at one end overshoots and loops back
/// (#1617's square wing tips), so the drawn hull is read back against the
/// box its stations draw - every station's centre a radius out each way -
/// with a millimetre along her axis and a hundredth of her girth across it.
/// (Between two stations of the same radius the spline bulges a fifth of a
/// per cent toward its neighbours' mean - a loop is tens of per cent.) The
/// hull is the first part every type draws, along her or stood on end: her
/// root's first child, or the floater's first under the hidden nodes that
/// carry her pulse (#1944).
#[test]
fn her_hull_never_loops_past_its_stations() {
    for Drawn {
        built, plan, what, ..
    } in every_drawn()
    {
        let mut hull = &built.children[0];
        while carries_a_pulse(hull) {
            hull = &hull.children[0];
        }
        let crate::pds::generator::GeneratorKind::Spine {
            points: stations, ..
        } = &hull.kind
        else {
            panic!("{what}: her first part is no hull sweep");
        };
        let slack = Vec3::splat(plan.girth() * 0.01 + 1e-3);
        let (lo, hi) = stations.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), s| {
                let c = Vec3::from(s.position.0);
                let r = Vec3::splat(s.radius.0);
                (lo.min(c - r), hi.max(c + r))
            },
        );
        for p in crate::world_builder::primitive_outline(&hull.kind) {
            assert!(
                p.cmpge(lo - slack).all() && p.cmple(hi + slack).all(),
                "{what}: her hull reaches {p:?}, outside its stations' {lo:?}..{hi:?}"
            );
        }
    }
}

/// Whether `g` is one of the hidden nodes at her origin that carry the
/// floater's pulse (#1944) - her body and her bell: a node that slides or
/// swells, which no other type's parts do, standing where it is drawn
/// unturned and unscaled. A tentacle's hub slides too, but hangs at the rim.
fn carries_a_pulse(g: &Generator) -> bool {
    (g.slide.is_some() || g.swell.is_some()) && g.transform == crate::pds::TransformData::default()
}

/// `root` with every part the floater's pulse carries hung on the root
/// itself, as it stands at rest: the body and bell nodes are drawn at her
/// origin unturned and unscaled, so their parts keep their places. A tree
/// with no such node - every other type's - comes back as it went.
fn pulse_hoisted(root: &Generator) -> Generator {
    fn hoist(g: &Generator, out: &mut Vec<Generator>) {
        if !carries_a_pulse(g) {
            out.push(g.clone());
            return;
        }
        let mut alone = g.clone();
        alone.children.clear();
        alone.slide = None;
        alone.swell = None;
        out.push(alone);
        for child in &g.children {
            hoist(child, out);
        }
    }
    let mut flat = root.clone();
    flat.children.clear();
    for child in &root.children {
        hoist(child, &mut flat.children);
    }
    flat
}

/// Every lit part she draws shows past the rest of her (#1619), on every
/// type at every blueprint extreme, on her fullest ladder: at least one
/// vertex in thirty of each sees out ([`sight::lit_shares`]). Read on a kit
/// that lights nothing but her lamps and windows, and the floater at rest
/// with what her pulse carries hung on her root ([`pulse_hoisted`]).
#[test]
fn every_lit_part_she_draws_shows() {
    let seed = airship_seeds(600)
        .find(|&s| !PartCtx::for_seed(s).materials.emissive_accents())
        .expect("some airship seed wears an unlit kit");
    let mut ctx = PartCtx::for_seed(seed);
    ctx.ornateness = OrnatenessTier::Ornate;
    for t in AirshipType::ALL {
        for bp in blueprints() {
            let plan = craft(t).plan(&bp);
            let shares = sight::lit_shares(&pulse_hoisted(&craft(t).build(
                &ctx,
                &SkyKit::for_seed(seed),
                &plan,
            )));
            let what = format!("a {} m {}, fineness {}", bp.length, t.label(), bp.fineness);
            assert!(shares.len() >= 3, "{what}: {} lit parts", shares.len());
            for (i, share) in shares {
                assert!(
                    share > 1.0 / 30.0,
                    "{what}: her lit part {i} shows {:.1} % of its vertices",
                    share * 100.0
                );
            }
        }
    }
}

/// A seeded airship's record stays inside the share of the soft budget a
/// drawn craft has ([`CRAFT_RECORD_SHARE`]; it was a third while she was
/// prims alone) - read off the saved records of real seeds, off the heaviest
/// drawn corner and off every dress, these two with what a record holds
/// beside the craft added on.
#[test]
fn a_seeded_airships_record_stays_well_inside_the_budget() {
    use crate::pds::avatar::AvatarRecord;
    use crate::pds::record_size::serialized_record_bytes;
    let mut worst = (0, String::new());
    let mut each = std::collections::BTreeMap::new();
    // What a record holds beside the craft that is drawn.
    let mut beside = 0;
    for s in airship_seeds(4_000) {
        let record = AvatarRecord::default_for_seed(s);
        let saved = serialized_record_bytes(&record).expect("a seeded record serializes");
        let drawn = serialized_record_bytes(record.body.visuals().expect("she draws a tree"));
        let hers = each
            .entry(AirshipType::for_seed(s).label())
            .or_insert((0, 0));
        *hers = (*hers).max((saved, s));
        beside = beside.max(saved - drawn.expect("an airship serializes"));
        if saved > worst.0 {
            worst = (saved, format!("seed {s}'s saved record"));
        }
    }
    println!("BESIDE {beside}, the heaviest seed {worst:?}, of each type {each:?}");
    for Drawn { built, what, .. } in every_drawn().into_iter().chain(every_dress()) {
        let bytes = serialized_record_bytes(&built).expect("an airship serializes") + beside;
        if bytes > worst.0 {
            worst = (bytes, what);
        }
    }
    assert!(
        worst.0 < CRAFT_RECORD_SHARE,
        "the heaviest, {}, is {} bytes, past a craft's share of {CRAFT_RECORD_SHARE}",
        worst.1,
        worst.0
    );
}

/// Ornateness adds parts and wear does not: the ladder is masses, and wear
/// is the finish kit's grime, and what has been mended.
///
/// A drawing is one node however much is drawn in it, so the ladder is read
/// in pieces: a prim is one, and so is each terminal of a grammar. Wear may
/// sew a patch on or darn a basket, which is drawn and never a prim: it is
/// held to the same prims on every tier, and to no fewer pieces.
#[test]
fn ornateness_adds_parts_and_wear_does_not() {
    fn prims(g: &Generator) -> usize {
        let drawn = matches!(g.kind, GeneratorKind::Shape { .. });
        usize::from(!drawn) + g.children.iter().map(prims).sum::<usize>()
    }
    fn pieces(g: &Generator) -> usize {
        let own = g.kind.shape_def().map_or(1, |def| {
            def.derive().map_or(0, |model| model.terminals.len())
        });
        own + g.children.iter().map(pieces).sum::<usize>()
    }
    let drawn = every_drawn();
    for chunk in drawn.chunks(9) {
        // Ornateness-major, wear-minor: [plain x3, adorned x3, ornate x3].
        let built: Vec<usize> = chunk.iter().map(|d| prims(&d.built)).collect();
        let n: Vec<usize> = chunk.iter().map(|d| pieces(&d.built)).collect();
        for tier in 0..3 {
            let what = &chunk[tier * 3].what;
            let row = &built[tier * 3..tier * 3 + 3];
            assert!(
                row.iter().all(|&k| k == row[0]),
                "{what}: wear changed the part count {row:?}"
            );
            let row = &n[tier * 3..tier * 3 + 3];
            assert!(
                row.is_sorted(),
                "{what}: wear took something off her: {row:?} pieces"
            );
        }
        assert!(
            n[0] < n[3] && n[3] < n[6],
            "{}: the ladder does not add parts ({} / {} / {})",
            chunk[0].what,
            n[0],
            n[3],
            n[6]
        );
        assert_eq!(chunk[0].ornateness, OrnatenessTier::Plain);
    }
}

/// She passes the gate landed (#1359 rule 6): her box stands under the air
/// draft and fits the narrowest gateway's mouth, at every blueprint extreme
/// and on every tier.
#[test]
fn she_stands_under_the_air_draft_and_inside_the_mouth() {
    use super::super::{AIR_DRAFT_CAP, GATEWAY_MOUTH};
    for Drawn { built, what, .. } in every_drawn() {
        let b = swept_bounds(&built);
        let (w, h) = (b.max.x - b.min.x, b.max.y - b.min.y);
        assert!(h < AIR_DRAFT_CAP, "{what}: {h:.3} m tall");
        assert!(w < GATEWAY_MOUTH, "{what}: {w:.3} m wide");
    }
}

/// What is drawn on her is dress: her box is measured without it, so it is
/// held to her box here - no pattern, load, flag or lamp may stand out of it
/// by more than a hand (on the hybrid, whose terrace lies on her very crown,
/// no lemon tree by more than a child's height), nor under her keel at all,
/// for she lands on it - and
/// to the gate with everything on, in every theme's dress on every errand.
#[test]
fn her_dress_stays_in_her_box() {
    use super::super::{AIR_DRAFT_CAP, GATEWAY_MOUTH};
    /// How far a drawing may stand out of the box, over and to the sides.
    const HAND: f32 = 0.06;
    const CHILD: f32 = 0.24;
    for Drawn {
        craft: t,
        built,
        what,
        ..
    } in every_drawn().into_iter().chain(every_dress())
    {
        let b = swept_bounds(&built);
        let (lo, hi) = (touch::lowest(&built), touch::highest(&built));
        let wide = touch::widest(&built);
        assert!(
            lo > b.min.y - 0.004,
            "{what}: something drawn hangs {:.3} m under her keel",
            b.min.y - lo
        );
        assert!(
            hi < b.max.y
                + if t == AirshipType::Hybrid {
                    CHILD
                } else {
                    HAND
                },
            "{what}: something drawn stands {:.3} m over her",
            hi - b.max.y
        );
        assert!(
            wide < b.max.x - b.min.x + 2.0 * HAND,
            "{what}: she draws {wide:.3} m wide in a box of {:.3}",
            b.max.x - b.min.x
        );
        assert!(hi - lo < AIR_DRAFT_CAP, "{what}: {:.3} m tall", hi - lo);
        assert!(wide < GATEWAY_MOUTH, "{what}: {wide:.3} m wide");
    }
}

/// The corners the guards sweep bound every seeded airship: a seed's hull is
/// never longer, shorter, fuller or slimmer than some corner's.
#[test]
fn the_corners_bound_every_seeded_airship() {
    let corners = AirshipBlueprint::corners();
    let lo = |f: fn(&AirshipBlueprint) -> f32| corners.iter().map(f).fold(f32::MAX, f32::min);
    let hi = |f: fn(&AirshipBlueprint) -> f32| corners.iter().map(f).fold(f32::MIN, f32::max);
    for s in airship_seeds(2000) {
        let bp = VehicleBlueprint::from_seed(s)
            .and_then(|b| b.airship().copied())
            .expect("an airship seed has an airship blueprint");
        assert!(
            (lo(|b| b.length)..=hi(|b| b.length)).contains(&bp.length),
            "seed {s}: length {} outside the corners",
            bp.length
        );
        assert!(
            (lo(|b| b.fineness)..=hi(|b| b.fineness)).contains(&bp.fineness),
            "seed {s}: fineness {} outside the corners",
            bp.fineness
        );
    }
}

/// Every type flies as its own feel says, and no two built types carry the
/// same feel tuple (so a new type that copies the hero's is a decision, not
/// an accident).
#[test]
fn every_airship_type_has_a_feel_of_her_own() {
    let feels = every_feel();
    for (i, (an, a)) in feels.iter().enumerate() {
        assert!(
            a.mass_factor > 0.0 && a.drive_accel > 0.0 && a.linear_damping > 0.0,
            "the {an} cannot fly: {a:?}"
        );
        for (bn, b) in feels.iter().skip(i + 1) {
            assert_ne!(a, b, "the {an} and the {bn} carry the same feel tuple");
        }
    }
}

/// How a box setter is known among her root's children.
type Is = Box<dyn Fn(&Generator) -> bool>;

/// A box setter: its name for the failure, and how it is known.
type Setter = (&'static str, Is);

/// One face of her box: its name, the setter that should set it, the box's
/// value there, and how a part's bounds are read on it.
type Face<'a> = (&'static str, &'a Setter, f32, fn(&Bounds) -> f32);

/// A part drawn in `m`.
fn made_of(m: &SovereignMaterialSettings) -> Is {
    let m = m.clone();
    Box::new(move |g| g.kind.common().is_some_and(|k| k.material == m))
}

/// A hub that turns or swings.
fn turning() -> Is {
    Box::new(|g| g.spin.is_some())
}

/// A lathe drawn in `m`: a cap or a cone.
fn lathe_of(m: &SovereignMaterialSettings) -> Is {
    let made = made_of(m);
    Box::new(move |g| matches!(g.kind, GeneratorKind::Lathe { .. }) && made(g))
}

/// A sphere drawn in `m`: a lamp, a dome or a pod.
fn sphere_of(m: &SovereignMaterialSettings) -> Is {
    let made = made_of(m);
    Box::new(move |g| matches!(g.kind, GeneratorKind::Sphere { .. }) && made(g))
}

/// A part either rule knows.
fn either(a: Is, b: Is) -> Is {
    Box::new(move |g| a(g) || b(g))
}

/// The parts that should set each face of a fan-out type's box, named for
/// the failure: her sides (one rule, since she is mirrored), her crown, her
/// keel, her nose and her tail. The Zeppelin's are pinned beside her, in
/// `zeppelin`.
fn box_setters(t: AirshipType, ctx: &PartCtx) -> Option<[Setter; 5]> {
    let adorned = ctx.ornateness != OrnatenessTier::Plain;
    let ornate = ctx.ornateness == OrnatenessTier::Ornate;
    Some(match t {
        AirshipType::Zeppelin => return None,
        AirshipType::Blimp => {
            let c = blimp_colours(ctx);
            [
                (
                    "her airscrews, or her band or its sign where her envelope is fuller than \
                     they reach",
                    either(turning(), either(made_of(&c.band), made_of(&c.lamp))),
                ),
                if adorned {
                    ("her beacon", sphere_of(&c.beacon))
                } else {
                    ("her envelope", made_of(&c.envelope))
                },
                if ornate {
                    ("her camera pod", sphere_of(&c.dark))
                } else {
                    ("her car", made_of(&c.car))
                },
                ("her mooring cone", lathe_of(&c.metal)),
                ("her tail light", sphere_of(&c.white)),
            ]
        }
        AirshipType::SteamDirigible => {
            let c = steam_colours(ctx);
            let gores = || either(made_of(&c.gore_a), made_of(&c.gore_b));
            [
                ("her envelope", gores()),
                ("her envelope", gores()),
                ("her pusher's disc", turning()),
                ("her nose cap", lathe_of(&c.fittings)),
                ("her tail cap", lathe_of(&c.fittings)),
            ]
        }
        AirshipType::SkyGalleon => {
            let c = galleon_colours(ctx);
            [
                ("her wing sails", made_of(&c.sail)),
                ("the band round her gasbag", made_of(&c.band)),
                ("her hull", made_of(&c.hull)),
                ("her nose cap", lathe_of(&c.gilt)),
                if ornate {
                    ("her pennant", made_of(&c.band))
                } else {
                    ("her tail cap", lathe_of(&c.gilt))
                },
            ]
        }
        AirshipType::HotAirBalloon => {
            let c = balloon_colours(ctx);
            let gores = || {
                let g = c.gores.clone();
                Box::new(move |n: &Generator| g.iter().any(|m| made_of(m)(n))) as Is
            };
            [
                ("her gores", gores()),
                (
                    "her gores or her crown cap",
                    either(gores(), made_of(&c.crown)),
                ),
                ("her basket", made_of(&c.wicker)),
                ("her gores", gores()),
                ("her gores", gores()),
            ]
        }
        AirshipType::Hybrid => {
            let c = hybrid_colours(ctx);
            [
                (
                    "her lobes, or her aft fans' ducts",
                    either(made_of(&c.hull), made_of(&c.duct)),
                ),
                if adorned {
                    (
                        "her upper tails, or her strobes",
                        either(made_of(&c.fins), sphere_of(&c.white)),
                    )
                } else {
                    ("her upper tails", made_of(&c.fins))
                },
                if adorned {
                    ("her sensor dome", sphere_of(&c.glass))
                } else {
                    ("her fore fans' ducts", made_of(&c.duct))
                },
                ("her lobes", made_of(&c.hull)),
                ("her lobes", made_of(&c.hull)),
            ]
        }
        AirshipType::Floater => {
            let c = floater_colours(ctx);
            [
                ("her margin", made_of(&c.margin)),
                ("her bell", made_of(&c.bell)),
                ("her tentacles", turning()),
                ("her margin", made_of(&c.margin)),
                // Her tentacles trail astern as drawn, and on her slimmest
                // bell their swing carries them past her margin (#1944).
                (
                    "her margin, or her tentacles swung astern",
                    either(made_of(&c.margin), turning()),
                ),
            ]
        }
    })
}

/// Every fan-out type's box is set by the parts that should set it, at
/// every blueprint extreme and on every tier, as the Zeppelin's is
/// (`zeppelin`) - because her box is MEASURED off her, the family's box
/// guard reads her tree back against itself and cannot see a part grow past
/// her ends or her sides (#1628's lesson). Audited for the closing sweep
/// (#1664): no face of any type is set by a part that should not set it.
/// The galleon's ornate pennant streams past her tail cap, and on a full
/// blueprint the blimp's band - or the sign in it, 5 mm proud of her - stands
/// wider than her airscrews reach. The floater's parts are read where her
/// pulse carries them, through the hidden nodes that carry it (#1944): her
/// margin at her bell's widest, her crown and keel at the ends of her heave.
#[test]
fn every_type_has_her_box_set_by_the_parts_that_should_set_it() {
    let mut ctx = PartCtx::for_seed(an_airship_seed());
    for t in AirshipType::ALL {
        for bp in blueprints() {
            let plan = craft(t).plan(&bp);
            for o in OrnatenessTier::ALL {
                ctx.ornateness = o;
                let Some(setters) = box_setters(t, &ctx) else {
                    continue;
                };
                let built = craft(t).build(&ctx, &SkyKit::for_seed(ctx.seed), &plan);
                let b = swept_bounds(&built);
                let what = format!(
                    "a {} m {}, fineness {}, {}",
                    bp.length,
                    t.label(),
                    bp.fineness,
                    o.label()
                );
                let [side, crown, keel, nose, tail] = &setters;
                let faces: [Face; 6] = [
                    ("side", side, b.max.x, |p| p.max.x),
                    ("other side", side, b.min.x, |p| p.min.x),
                    ("crown", crown, b.max.y, |p| p.max.y),
                    ("keel", keel, b.min.y, |p| p.min.y),
                    ("nose", nose, b.max.z, |p| p.max.z),
                    ("tail", tail, b.min.z, |p| p.min.z),
                ];
                for (face, (name, is), want, of) in faces {
                    let mut parts: Vec<(&Generator, bool)> = Vec::new();
                    let mut open: Vec<(&Generator, bool)> =
                        built.children.iter().map(|g| (g, false)).collect();
                    while let Some((g, carried)) = open.pop() {
                        if carries_a_pulse(g) {
                            open.extend(g.children.iter().map(|c| (c, true)));
                        } else if is(g) {
                            parts.push((g, carried));
                        }
                    }
                    assert!(!parts.is_empty(), "{what}: she draws no {name}");
                    assert!(
                        parts.iter().any(|&(g, carried)| {
                            let b = if carried {
                                swept_bounds_of(&built, g)
                            } else {
                                swept_bounds(g)
                            };
                            (of(&b) - want).abs() < 1e-4
                        }),
                        "{what}: her box's {face} ({want:.4}) is not set by {name}"
                    );
                }
            }
        }
    }
}

/// Prints the box and the mass scale of every airship seed.
#[test]
#[ignore]
fn probe_her_box() {
    for s in airship_seeds(3000) {
        let (_, half, hull) = feel_and_box(s);
        println!("BOX {s} {half:?} {hull:?}");
    }
}

/// Prints what every type weighs in every dress (bytes): her record, and
/// the length of every grammar in it - one past 16,384 is cut off by the
/// sanitiser.
#[test]
#[ignore]
fn probe_what_her_dress_weighs() {
    use crate::pds::record_size::serialized_record_bytes;
    fn books(g: &Generator, out: &mut Vec<usize>) {
        if let GeneratorKind::Shape { grammar_source, .. } = &g.kind {
            out.push(grammar_source.len());
            if std::env::var("GRAMMAR").is_ok() {
                println!("GRAMMAR\n{grammar_source}\nEND");
            }
        }
        for child in &g.children {
            books(child, out);
        }
    }
    for Drawn { built, what, .. } in every_dress() {
        let mut lengths = Vec::new();
        books(&built, &mut lengths);
        let bytes = serialized_record_bytes(&built).expect("serializes");
        println!("WEIGHS {bytes} {what} {lengths:?}");
    }
}

/// Prints what each part of every type is and how many triangles it draws:
/// where a hull's facets go.
#[test]
#[ignore]
fn probe_where_an_airship_spends_her_triangles() {
    use crate::world_builder::build_primitive_mesh;
    fn walk(g: &Generator, name: &str, out: &mut Vec<(usize, String)>) {
        let n = match g.kind.shape_def() {
            Some(def) => def.triangles().len(),
            None if matches!(g.kind, GeneratorKind::ParticleSystem(_)) => 0,
            None => {
                let mesh = build_primitive_mesh(&g.kind).mesh;
                mesh.indices().map_or(0, |i| i.len() / 3)
            }
        };
        let kind: String = format!("{:?}", g.kind).chars().take(40).collect();
        out.push((n, format!("{name} {kind}")));
        for (i, child) in g.children.iter().enumerate() {
            walk(child, &format!("{name}/{i}"), out);
        }
    }
    for t in AirshipType::ALL {
        let drawn = every_dress().into_iter().find(|d| d.craft == t);
        let mut out = Vec::new();
        walk(&drawn.expect("a dress").built, "0", &mut out);
        println!(
            "SPENT {} {}",
            t.label(),
            out.iter().map(|o| o.0).sum::<usize>()
        );
        for (n, what) in out.iter().filter(|o| o.0 >= 400) {
            println!("SPENT   {n} {what}");
        }
    }
}
