//! What a world has to be found, held against the land the game makes of it.

use std::collections::BTreeMap;

use super::*;
use crate::pds::{Placement, RoomRecord};
use crate::seeded::names::FIND;

fn survey_worlds() -> usize {
    std::env::var("FINDS_WORLDS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(60)
}

/// The record of a seed's world on its own ground, and what is in it.
fn world(seed: u64) -> (Recipe, RoomRecord) {
    let recipe = Recipe::for_seed(seed);
    let record = crate::room::build::build_room_of(recipe, "did:plc:finds").0;
    (recipe, record)
}

fn weight(record: &RoomRecord) -> usize {
    serde_json::to_string(record).expect("a record").len()
}

/// How many boards of places a record has.
fn places(record: &RoomRecord) -> usize {
    let boards = record.generators.keys();
    boards
        .filter(|name| name.starts_with("seeded_find_note_"))
        .count()
}

/// Every world has places to find, and none weighs more than a world can
/// carry; its tunnels are dug (`FINDS_WORLDS=300` for more of them than a test
/// run looks at).
#[test]
fn every_world_has_places_to_find() {
    let worlds = std::env::var("FINDS_WORLDS").map_or(24, |_| survey_worlds());
    let (mut two, mut dug) = (0, 0);
    for seed in 0..worlds as u64 {
        let (recipe, record) = world(seed);
        let count = places(&record);
        // A small island in a sea has room for two now and then.
        assert!(
            (2..=5).contains(&count),
            "{seed} {:?}: {count}",
            recipe.land
        );
        two += usize::from(count == 2);
        let own: usize = record
            .generators
            .iter()
            .filter(|(name, _)| name.starts_with(FIND))
            .map(|(_, built)| serde_json::to_string(built).expect("one").len())
            .sum();
        assert!(own < 90_000, "{seed}: {own} bytes");
        dug += tunnels_dug(seed, &record);
        // Its fires are fires (#2171).
        let painted = crate::catalogue::renew::old_fires_of_world(&record);
        assert_eq!(painted, 0, "{seed}: painted flames");
        // Under the 900 KiB past which its live updates are packed first.
        assert!(
            weight(&record) < 910_000,
            "{seed}: {} bytes",
            weight(&record)
        );
    }
    assert!(two * 20 <= worlds, "{two} of {worlds} have two only");
    assert!(dug > 0, "no tunnel in {worlds} worlds");
}

/// How many tunnels `record` has: what a line asks for the land really digs,
/// none refused for too little rock over it, and each cave is one.
fn tunnels_dug(seed: u64, record: &RoomRecord) -> usize {
    let terrain = crate::pds::find_terrain_config(record).expect("a terrain");
    let asked = terrain.shapes.iter().filter_map(|shape| shape.piece());
    let asked = asked
        .filter(|piece| piece.kind == LandShapeKind::Tunnel)
        .count();
    if asked == 0 {
        return 0;
    }
    let land = crate::terrain::rebuild_terrain_for_record(record);
    let told = land
        .tunnels()
        .map(|t| t.told().to_vec())
        .unwrap_or_default();
    assert_eq!(told.len(), asked, "{seed}");
    assert!(told.iter().all(Result::is_ok), "{seed}: {told:?}");
    asked
}

/// A trail ends at each place, and the place keeps its own ground: nothing a
/// scatter grows stands in it nor on the last of the way.
#[test]
fn trees_keep_off_the_last_of_the_way() {
    use overlands_records::grounds::keep_off::{AsWritten, kept_ground};
    let (_, record) = world(1);
    let kept = kept_ground(&record, &AsWritten);
    let steps = record.placements.iter().filter_map(|one| match one {
        Placement::Absolute {
            generator_ref,
            transform,
            ..
        } if stand::is_step(generator_ref) => Some(transform.translation.0),
        _ => None,
    });
    let mut count = 0;
    for [x, _, z] in steps {
        count += 1;
        let near = |r: f32| {
            let at = [x + r, z];
            kept.iter().any(|&(kx, kz, r2)| {
                let off = apart(at, [kx, kz]);
                off * off < r2
            })
        };
        assert!(near(0.0) && near(5.0), "{x} {z}");
    }
    assert!(count >= 9, "{count} stones");
}

/// A look at many worlds, for whoever changes how they are sited:
/// `FINDS_WORLDS=300 ... survey -- --ignored --nocapture`.
#[test]
#[ignore = "a survey to read"]
fn survey() {
    let mut lands: BTreeMap<String, (usize, usize, usize, usize)> = BTreeMap::new();
    let (mut kinds, mut names) = (BTreeMap::<String, usize>::new(), 0);
    let mut told: BTreeMap<String, usize> = BTreeMap::new();
    let (mut most, mut heaviest, mut slow) = (0, 0, 0.0_f32);
    let mut few = Vec::new();
    for seed in 0..survey_worlds() as u64 {
        let began = std::time::Instant::now();
        let (recipe, record) = world(seed);
        slow = slow.max(began.elapsed().as_secs_f32());
        let own: usize = record
            .generators
            .iter()
            .filter(|(name, _)| name.starts_with(FIND))
            .map(|(_, built)| serde_json::to_string(built).expect("one").len())
            .sum::<usize>()
            + 214
                * record
                    .placements
                    .iter()
                    .filter(|p| p.generator_ref().is_some_and(|name| name.starts_with(FIND)))
                    .count();
        most = most.max(own);
        heaviest = heaviest.max(weight(&record));
        let terrain = crate::pds::find_terrain_config(&record).expect("a terrain");
        let tunnels: Vec<ShapedPiece> = terrain
            .shapes
            .iter()
            .filter_map(|shape| shape.piece().cloned())
            .filter(|piece| piece.kind == LandShapeKind::Tunnel)
            .collect();
        let count = record
            .generators
            .keys()
            .filter(|name| name.starts_with("seeded_find_note_"))
            .count();
        let line = lands.entry(format!("{:?}", recipe.land)).or_default();
        line.0 += 1;
        line.1 += count;
        for piece in &tunnels {
            if piece.end == crate::pds::TunnelEnd::Cave {
                line.3 += 1;
            } else {
                line.2 += 1;
            }
        }
        if count < 3 {
            few.push((seed, recipe.land, count));
        }
        names += record
            .generators
            .keys()
            .filter(|name| name.starts_with("seeded_find_post_"))
            .count();
        for (name, built) in &record.generators {
            if name.starts_with("seeded_find_note_") {
                for words in crate::pds::sign_words::words_of(built) {
                    let name = words.text.lines().next().unwrap_or_default().to_string();
                    *kinds.entry(name).or_default() += 1;
                }
            }
        }
        if !tunnels.is_empty() {
            let land = crate::terrain::rebuild_terrain_for_record(&record);
            for (piece, one) in tunnels.iter().zip(
                land.tunnels()
                    .map(|t| t.told().to_vec())
                    .unwrap_or_default(),
            ) {
                let word = match &one {
                    Ok(one) => format!("{:?} dug, cave {}", piece.end, one.cave),
                    Err(why) => format!("{:?} {why:?} ({seed}, {:?})", piece.end, recipe.land),
                };
                *told.entry(word).or_default() += 1;
            }
        }
    }
    println!("land: worlds, places, ways through, caves");
    for (land, line) in lands {
        println!("{land}: {line:?}");
    }
    println!("{kinds:#?}\nposts {names}\n{told:#?}");
    println!("weigh {most} at the most, the record {heaviest}; the slowest world {slow} s");
    println!("too few: {few:?}");
}

/// Which places a few seeds have: `FINDS_SEEDS=1,2 ... list_places`.
#[test]
#[ignore = "a list to read"]
fn list_places() {
    let seeds = std::env::var("FINDS_SEEDS").unwrap_or_else(|_| "0,1,2,3".into());
    for seed in seeds.split(',').filter_map(|seed| seed.trim().parse().ok()) {
        let (recipe, record) = world(seed);
        println!(
            "== {seed} {:?} {:?} {:?}",
            recipe.theme, recipe.land, recipe.place
        );
        for placement in &record.placements {
            let Placement::Absolute {
                generator_ref,
                transform,
                ..
            } = placement
            else {
                continue;
            };
            if generator_ref.starts_with("seeded_find_note_") {
                let words = crate::pds::sign_words::words_of(&record.generators[generator_ref]);
                let text = words
                    .first()
                    .map(|w| w.text.replace('\n', " "))
                    .unwrap_or_default();
                println!(
                    "{generator_ref} {:?} {:?} {text}",
                    transform.translation.0, transform.rotation.0
                );
            }
        }
    }
}

/// What each thing at the places weighs, over many worlds.
#[test]
#[ignore = "a survey to read"]
fn weigh_things() {
    let mut weights: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();
    let mut wholes = Vec::new();
    for seed in 0..survey_worlds() as u64 {
        let (_, record) = world(seed);
        let mut whole = 0;
        for (name, built) in &record.generators {
            let Some(word) = name.strip_prefix(FIND) else {
                continue;
            };
            let word = word
                .trim_end_matches(|c: char| c.is_ascii_digit())
                .to_string();
            let bytes = serde_json::to_string(built).expect("one").len();
            whole += bytes;
            let line = weights.entry(word).or_default();
            *line = (line.0 + 1, line.1 + bytes, line.2.max(bytes));
        }
        let stood = record
            .placements
            .iter()
            .filter(|p| p.generator_ref().is_some_and(|name| name.starts_with(FIND)))
            .count();
        wholes.push((whole, stood));
    }
    let mut lines: Vec<_> = weights.into_iter().collect();
    lines.sort_by_key(|(_, line)| std::cmp::Reverse(line.1));
    for (word, (n, all, most)) in lines {
        println!("{word}: {n} times, {} on average, {most} at most", all / n);
    }
    wholes.sort();
    println!("{wholes:?}");
}
