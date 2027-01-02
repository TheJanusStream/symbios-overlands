//! Every plan on every land it is met on: what holds of a place whoever laid
//! it out.

use super::*;
use crate::room::build::{Outline, outline};
use crate::room::settlement::ground_radius;
use crate::seeded::LandKind;

/// Each kind of place on each land a seed can stand it on, with the recipe of
/// some seed that does, and its outline.
fn each(mut look: impl FnMut(&str, &Recipe, &Outline)) {
    let mut met = std::collections::HashMap::new();
    for seed in 0..4000u64 {
        let recipe = Recipe::for_seed(seed);
        met.entry((recipe.place, recipe.land)).or_insert(recipe);
    }
    assert!(met.len() > PlaceKind::ALL.len() * LandKind::ALL.len() / 2);
    let mut met: Vec<Recipe> = met.into_values().collect();
    met.sort_by_key(|recipe| recipe.seed);
    for recipe in met {
        let name = format!(
            "seed {}, {:?} on {:?}, {:?}",
            recipe.seed, recipe.place, recipe.land, recipe.theme
        );
        look(&name, &recipe, &outline(recipe));
    }
}

/// What a street takes, piece by piece.
fn paving(street: &Street) -> impl Iterator<Item = Lot> {
    street.line.windows(2).map(|pair| {
        let (a, b) = (pair[0], pair[1]);
        Lot {
            frame: Frame::new(
                [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5],
                [b[0] - a[0], b[1] - a[1]],
            ),
            half: [street.width * 0.5, apart(a, b) * 0.5],
        }
    })
}

/// No two houses stand in one another, none on a street or a square, none in
/// a building; and there is something there to arrive at.
#[test]
fn nothing_stands_in_anything_else() {
    each(|name, _, Outline { town, .. }| {
        let lots: Vec<&Lot> = town.plots.iter().map(|plot| &plot.lot).collect();
        for (i, lot) in lots.iter().enumerate() {
            for other in &lots[i + 1..] {
                assert!(!lot.meets(other, 0.0), "{name}: two houses, {lot:?}");
            }
            for street in &town.streets {
                assert!(
                    paving(street).all(|piece| !lot.meets(&piece, 0.0)),
                    "{name}: a house on a street, {lot:?}"
                );
            }
            for square in &town.squares {
                assert!(!lot.meets(square, 0.0), "{name}: on a square, {lot:?}");
            }
            for stand in town.stands.iter().chain([&town.landmark]) {
                let ground = Lot {
                    frame: stand.frame,
                    half: [stand.room * 0.8; 2],
                };
                assert!(!lot.meets(&ground, 0.0), "{name}: in a building, {lot:?}");
            }
            for (tree, _) in &town.trees {
                assert!(lot.off(*tree) > 1.0, "{name}: a tree in a house");
            }
        }
        for (i, stand) in town.stands.iter().enumerate() {
            for other in town.stands[i + 1..].iter().chain([&town.landmark]) {
                let off = apart(stand.frame.at, other.frame.at);
                assert!(
                    off > (stand.room + other.room) * 0.8,
                    "{name}: two buildings {off} m apart, {stand:?} {other:?}"
                );
            }
        }
    });
}

/// Houses, buildings and the visitor stand on dry ground, and nearly level.
#[test]
fn a_place_stands_dry() {
    each(|name, _, outline| {
        let Outline {
            town,
            probe,
            recipe,
            ..
        } = outline;
        for plot in &town.plots {
            let up = probe.height_between(plot.lot.frame.at) - probe.water_y();
            assert!(up > 1.0, "{name}: a house {up} m over the water");
        }
        let up = |at| probe.height_between(at) - probe.water_y();
        let landmark = up(town.landmark.frame.at);
        assert!(landmark > 0.8, "{name}: the landmark {landmark} m up");
        let landing = probe.footprint(town.arrival.at, 3.0);
        let level = landing.above_water > 0.4 && landing.steepest < 0.35;
        // A mole is narrower than what is read here, the sea on both sides.
        let on_a_mole = recipe.place == PlaceKind::HarbourFront && up(town.arrival.at) > 0.8;
        assert!(level || on_a_mole, "{name}: the landing {landing:?}");
    });
}

/// A visitor lands in the open, near enough to see what the world is known
/// for, and there is a place to walk through.
#[test]
fn a_visitor_arrives_in_front_of_something() {
    each(|name, _, Outline { town, style, .. }| {
        let at = town.arrival.at;
        for plot in &town.plots {
            assert!(plot.lot.off(at) > 1.5, "{name}: lands in a house");
        }
        for stand in town.stands.iter().chain([&town.landmark]) {
            let off = apart(stand.frame.at, at);
            assert!(off > stand.room + 2.0, "{name}: lands in a building");
        }
        let far = apart(town.landmark.frame.at, at);
        println!(
            "{name}: the landmark {far:.0} m off, {:.0} tall",
            style.landmark.top
        );
        assert!(
            (18.0..460.0).contains(&far),
            "{name}: the landmark {far} m off"
        );
        let huts = town.things.iter().filter(|thing| thing.used == Use::Hut);
        let built = town.plots.len() + town.stands.len() + huts.count();
        assert!(built >= 3, "{name}: only {built} buildings");
        assert!(!town.things.is_empty(), "{name}: nothing beside the ways");
    });
}

/// Who sees a place from outside is led in (#2123): lights stand beside the
/// way from their feet to it, none of them on it nor at the visitor's elbow.
#[test]
fn lights_lead_a_visitor_from_outside_in() {
    let (mut led, mut all) = (0, 0);
    each(|name, _, Outline { town, .. }| {
        let mut lights = 0;
        for light in town.things.iter().filter(|thing| thing.used == Use::Light) {
            let at = light.stand.frame.at;
            lights += 1;
            let off = apart(at, town.arrival.at);
            assert!(off > 5.0, "{name}: a light {off} m from the visitor");
            for street in &town.streets {
                let mut runs = street.line.windows(2);
                let clear = runs.all(|run| {
                    crate::room::paths::off_segment(at, run[0], run[1]) > street.width * 0.5
                });
                assert!(clear, "{name}: a light on a street");
            }
        }
        led += usize::from(lights > 1);
        all += 1;
    });
    println!("{led} of {all} are led in");
    assert!(led * 5 > all * 2, "only {led} of {all} are led in");
}

/// The same recipe lays out the same place.
#[test]
fn a_plan_is_drawn_alike_every_time() {
    let recipe = Recipe::for_seed(151);
    let (a, b) = (outline(recipe), outline(recipe));
    assert_eq!(format!("{:?}", a.town), format!("{:?}", b.town));
}

/// From the door of a house one walks into a trodden way leads to the next
/// street or square (#2174): short, to the front, and through no house. One
/// that stands off every way, or behind others, has none.
#[test]
fn a_trodden_way_leads_to_an_open_door() {
    let (mut with, mut all) = (0, 0);
    for recipe in (0..240u64).map(Recipe::for_seed) {
        let drawn = outline(recipe);
        let Outline {
            style, land, town, ..
        } = &drawn;
        let dressed = dress::dress(&recipe, town, style, land, &drawn.probe, style.court);
        let place = &dressed.plan.clusters[0];
        let open = place.landmark.iter().chain(&place.secondaries);
        let open = open.filter(|member| {
            crate::catalogue::by_slug(member.slug).is_some_and(|entry| entry.walk_in().is_some())
        });
        all += open.count();
        let ways = doorways::trodden(town, place);
        with += ways.len();
        for way in &ways {
            let long = length(way);
            assert!(
                (2.0..50.0).contains(&long),
                "seed {}: {long} m",
                recipe.seed
            );
            for at in way.iter().skip(1) {
                let in_it = town.plots.iter().any(|plot| plot.lot.off(*at) <= 0.0);
                assert!(!in_it, "seed {}: a way into a house", recipe.seed);
            }
        }
    }
    println!("{with} ways to {all} open houses");
    assert!(all > 60, "{all} open houses");
    assert!(with * 10 >= all * 8, "{with} ways to {all} open houses");
}

/// Every style stands a house to walk into in its settlements (#2174),
/// at its own size; only a place with no room that large goes without. Where
/// the landmark is one - a saloon, a dojo, a barn - it needs no other, and a
/// style whose only one is as large as a barn has no stand for it beside
/// another landmark. And it is one more: where another building has room as well,
/// another building stands there.
#[test]
fn a_settlement_has_a_house_to_walk_into() {
    let (mut with, mut all) = (0, 0);
    let mut without: Vec<_> = crate::seeded::ThemeArchetype::ALL.to_vec();
    let recipes = (0..600u64).map(Recipe::for_seed);
    for recipe in recipes {
        let drawn = outline(recipe);
        let Outline {
            style, land, town, ..
        } = &drawn;
        let led = style.landmark.entry.walk_in().is_some();
        if led
            || !style
                .buildings(land.kind)
                .iter()
                .any(|one| one.walk_in().is_some() && one.footprint().clearance <= 10.0)
        {
            continue;
        }
        let dressed = dress::dress(&recipe, town, style, land, &drawn.probe, style.court);
        let open: Vec<_> = dressed.plan.clusters[0]
            .secondaries
            .iter()
            .filter(|member| {
                crate::catalogue::by_slug(member.slug).is_some_and(|e| e.walk_in().is_some())
            })
            .collect();
        assert!(
            open.iter().all(|member| member.scale >= 0.8),
            "seed {}: a door to stoop at",
            recipe.seed
        );
        for member in &open {
            let falls = drawn.probe.footprint(member.offset, 5.0).relief;
            assert!(falls <= 0.9, "seed {}: {falls} m of steps", recipe.seed);
        }
        let mut others = town.stands.iter().filter(|stand| {
            !open.iter().any(|member| member.offset == stand.frame.at)
                && style.buildings(land.kind).iter().any(|entry| {
                    entry.walk_in().is_none() && ground_radius(*entry, 0.8) <= stand.room
                })
        });
        assert!(
            others.next().is_none() || dressed.plan.clusters[0].secondaries.len() > open.len(),
            "seed {}: nothing but the house one walks into",
            recipe.seed
        );
        all += 1;
        with += usize::from(open.iter().any(|member| member.scale >= 0.95));
        if !open.is_empty() {
            without.retain(|theme| *theme != recipe.theme);
        }
        println!(
            "seed {} {:?} {:?}: {} of {:?}",
            recipe.seed,
            recipe.theme,
            recipe.place,
            open.len(),
            town.stands
                .iter()
                .map(|one| {
                    let falls = drawn.probe.footprint(one.frame.at, 7.0).relief;
                    let taken = open.iter().any(|m| m.offset == one.frame.at);
                    (one.room, falls, taken)
                })
                .collect::<Vec<_>>()
        );
    }
    println!("{with} of {all} have one");
    assert!(with * 10 >= all * 8, "only {with} of {all} have one");
    assert!(without.is_empty(), "no house to walk into in {without:?}");
}
