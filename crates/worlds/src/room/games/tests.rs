//! Every game held against the world as it is drawn: the land the game makes
//! of the record, walked on by somebody who knows nothing of how it was laid.

use std::collections::{BTreeMap, BinaryHeap};

use crate::play::check;

use super::*;
use crate::pds::RoomRecord;
use crate::pds::generator::GeneratorKind;
use crate::pds::play::ZoneRole;
use crate::pds::rules::{RuleAction, RuleTrigger};
use crate::seeded::names::FIND;

fn many(name: &str, else_: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(else_)
}

fn world(seed: u64, game: Game) -> RoomRecord {
    let mut recipe = Recipe::for_seed(seed);
    recipe.game = game;
    crate::room::build::build_room_of(recipe, "did:plc:games").0
}

/// The game a record has: its title.
fn title(record: &RoomRecord) -> Option<String> {
    check::game_names(record).into_iter().next()
}

/// What the game weighs in the record, in bytes, and the parts it draws.
fn weight(record: &RoomRecord, title: &str) -> (usize, usize) {
    fn nodes(built: &Generator) -> usize {
        1 + built.children.iter().map(nodes).sum::<usize>()
    }
    let ours = |name: &str| name.starts_with(GAME) || name == title;
    let bytes = |text: Result<String, _>| text.map_or(0, |text: String| text.len());
    let made: usize = record
        .generators
        .iter()
        .filter(|(name, _)| ours(name))
        .map(|(name, built)| name.len() + 4 + bytes(serde_json::to_string(built)))
        .sum();
    let placed = record
        .placements
        .iter()
        .filter(|one| one.generator_ref().is_some_and(ours));
    let (mut stood, mut parts) = (0, 0);
    for one in placed {
        stood += bytes(serde_json::to_string(one)) + 1;
        parts += one
            .generator_ref()
            .and_then(|name| record.generators.get(name))
            .map_or(0, nodes);
    }
    (made + stood, parts)
}

/// Somebody on foot, two metres a step, on the drawn land.
struct Walker {
    n: usize,
    half: f32,
    open: Vec<bool>,
    height: Vec<f32>,
    /// A tunnel's two mouths.
    doors: Vec<[usize; 2]>,
}

const STRIDE: f32 = 2.0;

impl Walker {
    fn new(record: &RoomRecord) -> Self {
        Self::of(record, false)
    }

    /// Somebody who `swims` as well, or keeps to the land.
    fn of(record: &RoomRecord, swims: bool) -> Self {
        let land = crate::terrain::rebuild_terrain_for_record(record);
        let config = crate::pds::find_terrain_config(record).expect("a terrain");
        let half = config.reach() - 12.0;
        let sea = crate::pds::room::water::room_water_level(record)
            .filter(|_| !swims)
            .unwrap_or(-1e4);
        let n = (2.0 * half / STRIDE) as usize + 1;
        let at = |c: usize| {
            [
                (c % n) as f32 * STRIDE - half,
                (c / n) as f32 * STRIDE - half,
            ]
        };
        let height: Vec<f32> = (0..n * n)
            .map(|c| land.world_height_at(at(c)[0], at(c)[1]))
            .collect();
        // Steeper than 42 degrees is a wall to a body, whichever way it goes.
        let walkable = |c: usize| {
            let [x, z] = at(c);
            let across = land.world_height_at(x + 1.0, z) - land.world_height_at(x - 1.0, z);
            let down = land.world_height_at(x, z + 1.0) - land.world_height_at(x, z - 1.0);
            across * across + down * down < 4.0 * 0.88 * 0.88
        };
        let mut open: Vec<bool> = (0..n * n)
            .map(|c| height[c] > sea - 0.8 && walkable(c))
            .collect();
        let mut shut = |x: f32, z: f32, r: f32| {
            let near = |v: f32| ((v + half) / STRIDE) as i32;
            for cz in near(z - r)..=near(z + r) + 1 {
                for cx in near(x - r)..=near(x + r) + 1 {
                    if (0..n as i32).contains(&cx) && (0..n as i32).contains(&cz) {
                        let c = cz as usize * n + cx as usize;
                        if apart(at(c), [x, z]) < r {
                            open[c] = false;
                        }
                    }
                }
            }
        };
        for (x, z, reach) in overlands_records::grounds::hamlet::hamlet_grounds(record) {
            // A round about a lot is wider than its house by the garden.
            shut(x, z, reach * 0.75);
        }
        for placement in &record.placements {
            let Placement::Absolute {
                generator_ref: name,
                transform,
                snap_to_terrain: true,
                avoid_water_clearance,
                ..
            } = placement
            else {
                continue;
            };
            let flat = ["step", "steps"]
                .iter()
                .any(|word| name.strip_prefix(FIND) == Some(word));
            if flat || name.starts_with(GAME) || name == "base_terrain" {
                continue;
            }
            let [x, _, z] = transform.translation.0;
            shut(x, z, avoid_water_clearance.0 * transform.scale.0[0] * 0.7);
        }
        // Nothing stands on a painted way (`no_path_runs_over_a_seeded_structure`),
        // however near its walls are; steep it may be all the same.
        let ways = &config.paths.lines;
        for two in ways.iter().flat_map(|line| line.windows(2)) {
            let (a, b) = (two[0].0, two[1].0);
            let steps = apart(a, b).ceil().max(1.0) as usize;
            for k in 0..=steps {
                let t = k as f32 / steps as f32;
                let p = [0, 1].map(|i| a[i] + (b[i] - a[i]) * t);
                let one = |v: f32| ((v + half) / STRIDE + 0.5).clamp(0.0, n as f32 - 1.0) as usize;
                let c = one(p[1]) * n + one(p[0]);
                open[c] = height[c] > sea - 0.8 && walkable(c);
            }
        }
        let mut walker = Self {
            n,
            half,
            open,
            height,
            doors: Vec::new(),
        };
        for shape in &config.shapes {
            let Some(piece) = shape.piece() else { continue };
            if piece.kind == crate::pds::LandShapeKind::Tunnel
                && let [a, .., b] = piece.points.as_slice()
            {
                walker.doors.push([a, b].map(|p| walker.cell(p.0)));
            }
        }
        walker
    }

    fn cell(&self, p: [f32; 2]) -> usize {
        let one =
            |v: f32| ((v + self.half) / STRIDE + 0.5).clamp(0.0, self.n as f32 - 1.0) as usize;
        one(p[1]) * self.n + one(p[0])
    }

    /// How far everything is from `from` (m).
    fn from(&self, from: [f32; 2]) -> Vec<f32> {
        let n = self.n as i32;
        let mut far = vec![f32::INFINITY; self.open.len()];
        let mut next = BinaryHeap::new();
        // One may stand a step beside what one stands at.
        for c in self.about(from, 4.0) {
            far[c] = 0.0;
            next.push((std::cmp::Reverse(0_u32), c));
        }
        while let Some((std::cmp::Reverse(mm), c)) = next.pop() {
            let here = mm as f32 / 1000.0;
            if here > far[c] + 0.01 {
                continue;
            }
            let (x, z) = (c as i32 % n, c as i32 / n);
            let mut go = |to: usize, long: f32| {
                if here + long < far[to] - 0.001 {
                    far[to] = here + long;
                    next.push((std::cmp::Reverse((far[to] * 1000.0) as u32), to));
                }
            };
            for dz in -1..=1 {
                for dx in -1..=1 {
                    let (tx, tz) = (x + dx, z + dz);
                    if (dx, dz) == (0, 0) || tx < 0 || tz < 0 || tx >= n || tz >= n {
                        continue;
                    }
                    let to = (tz * n + tx) as usize;
                    let long = STRIDE * ((dx * dx + dz * dz) as f32).sqrt();
                    let steep = (self.height[to] - self.height[c]).abs() / long;
                    if self.open[to] && steep < 0.85 {
                        go(to, long);
                    }
                }
            }
            for door in &self.doors {
                let near = |a: usize| {
                    let off = |v: usize| [(v % self.n) as f32, (v / self.n) as f32];
                    apart(off(a), off(c)) < 2.5
                };
                let long = STRIDE
                    * apart(
                        [(door[0] % self.n) as f32, (door[0] / self.n) as f32],
                        [(door[1] % self.n) as f32, (door[1] / self.n) as f32],
                    );
                if near(door[0]) {
                    go(door[1], long);
                } else if near(door[1]) {
                    go(door[0], long);
                }
            }
        }
        far
    }

    /// The open cells within `r` metres of `p`.
    fn about(&self, p: [f32; 2], r: f32) -> Vec<usize> {
        let k = (r / STRIDE) as i32 + 1;
        let c = self.cell(p) as i32;
        let n = self.n as i32;
        let (x, z) = (c % n, c / n);
        (-k..=k)
            .flat_map(|dz| (-k..=k).map(move |dx| (x + dx, z + dz)))
            .filter(|&(x, z)| (0..n).contains(&x) && (0..n).contains(&z))
            .map(|(x, z)| (z * n + x) as usize)
            .filter(|&c| {
                let at = [
                    (c % self.n) as f32 * STRIDE - self.half,
                    (c / self.n) as f32 * STRIDE - self.half,
                ];
                self.open[c] && apart(at, p) <= r
            })
            .collect()
    }

    /// How far it is to within `r` of `p`, as `far` has it (m).
    fn to(&self, far: &[f32], p: [f32; 2], r: f32) -> Option<f32> {
        let least = self
            .about(p, r)
            .into_iter()
            .map(|c| far[c])
            .fold(f32::MAX, f32::min);
        (least < f32::MAX).then_some(least)
    }
}

impl Walker {
    /// The way from `a` to `b`, a point every few steps.
    fn way(&self, a: [f32; 2], b: [f32; 2]) -> Vec<[f32; 2]> {
        let far = self.from(b);
        let at = |c: usize| {
            [
                (c % self.n) as f32 * STRIDE - self.half,
                (c / self.n) as f32 * STRIDE - self.half,
            ]
        };
        let start = self
            .about(a, 4.5)
            .into_iter()
            .min_by(|&x, &y| far[x].total_cmp(&far[y]));
        let Some(mut c) = start.filter(|&c| far[c].is_finite()) else {
            return Vec::new();
        };
        let mut way = vec![at(c)];
        while far[c] > 0.0 && way.len() < 4000 {
            let mut next: Vec<usize> = self.about(at(c), STRIDE * 1.5);
            for door in &self.doors {
                for (here, there) in [(door[0], door[1]), (door[1], door[0])] {
                    if apart(at(here), at(c)) < STRIDE * 2.5 {
                        next.push(there);
                    }
                }
            }
            let Some(to) = next.into_iter().min_by(|&x, &y| far[x].total_cmp(&far[y])) else {
                break;
            };
            if far[to] >= far[c] {
                break;
            }
            c = to;
            way.push(at(c));
        }
        way.push(b);
        way
    }
}

/// The way through the game of the account `GAMES_DID`, piece by piece, for
/// a body that is led by points.
#[test]
#[ignore = "a list to read"]
fn lead_through() {
    let did = std::env::var("GAMES_DID").expect("GAMES_DID");
    let record = crate::room::build::build_room_for_did(&did);
    let walker = Walker::new(&record);
    let mut pieces = stands(&record);
    if let Ok(only) = std::env::var("GAMES_ONLY") {
        let rank = |name: &str| {
            only.split(',')
                .position(|word| name[GAME.len()..].starts_with(word))
        };
        pieces.retain(|(name, ..)| rank(name).is_some());
        pieces.sort_by_key(|(name, ..)| rank(name));
    }
    let mut at = record.default_landing.as_ref().expect("a landing").pos.0;
    while !pieces.is_empty() {
        // The nearest of those that are alike.
        let first = pieces[0].0.clone();
        let alike = pieces
            .iter()
            .take_while(|(name, ..)| *name == first)
            .count();
        let nearest = (0..alike)
            .min_by(|&a, &b| apart(pieces[a].1, at).total_cmp(&apart(pieces[b].1, at)))
            .unwrap_or(0);
        let (name, to, _) = pieces.remove(nearest);
        let way: Vec<[f32; 2]> = walker.way(at, to);
        println!("LEG {} {way:?}", &name[GAME.len()..]);
        at = to;
    }
}

/// Where each copy of the game's pieces stands: name, place, and whether on
/// the land.
fn stands(record: &RoomRecord) -> Vec<(String, [f32; 2], bool)> {
    let ours = record.placements.iter().filter_map(|one| match one {
        Placement::Absolute {
            generator_ref,
            transform,
            snap_to_terrain,
            ..
        } if generator_ref.starts_with(GAME) => {
            let [x, _, z] = transform.translation.0;
            Some((generator_ref.clone(), [x, z], *snap_to_terrain))
        }
        _ => None,
    });
    ours.collect()
}

/// What is wrong with the game of `record`, as somebody finds who plays it.
fn faults(record: &RoomRecord) -> Vec<String> {
    let mut wrong = Vec::new();
    let Some(title) = title(record) else {
        return vec!["no game".into()];
    };
    for report in std::iter::once(check::check_game(record, &title))
        .chain(
            check::course_names(record)
                .iter()
                .map(|name| check::check_course(record, name, None)),
        )
        .chain(
            check::hunt_names(record)
                .iter()
                .map(|name| check::check_hunt(record, name)),
        )
    {
        if !report.is_clear() {
            wrong.push(format!("{:?}", report.findings));
        }
    }
    let (bytes, parts) = weight(record, &title);
    if bytes > 60_000 || parts > 300 {
        wrong.push(format!("{bytes} bytes, {parts} parts"));
    }
    let walker = Walker::new(record);
    let land = record.default_landing.as_ref().expect("a landing").pos.0;
    let home = walker.from(land);
    for (name, at, snapped) in stands(record) {
        // What lies in a cave is as far as its mouth, which the places' own
        // test walks to.
        if snapped && walker.to(&home, at, 4.5).is_none() {
            wrong.push(format!("nobody gets to {name} at {at:?}"));
        }
    }
    // Nothing to be picked up lies inside what stands there.
    let built: Vec<(&str, [f32; 2], f32)> = record
        .placements
        .iter()
        .filter_map(|one| match one {
            Placement::Absolute {
                generator_ref,
                transform,
                avoid_water_clearance,
                ..
            } if !generator_ref.starts_with(GAME)
                // A house's corner is not its round, and its lot is asked.
                && !generator_ref.starts_with("landmark")
                && (!generator_ref.starts_with("settlement_")
                    || generator_ref.starts_with("settlement_prop_"))
                && !["step", "steps"]
                    .iter()
                    .any(|word| generator_ref.strip_prefix(FIND) == Some(word)) =>
            {
                let [x, _, z] = transform.translation.0;
                let wide = avoid_water_clearance.0 * transform.scale.0[0];
                Some((generator_ref.as_str(), [x, z], wide))
            }
            _ => None,
        })
        .collect();
    for (name, at, _) in stands(record) {
        if name.strip_prefix(GAME) != Some("token") {
            continue;
        }
        for (thing, there, wide) in &built {
            if apart(*there, at) < wide + 0.3 {
                wrong.push(format!("a token at {at:?} in {thing}"));
            }
        }
    }
    // Every clock is long enough for the way it is started on.
    let place = |word: &str| {
        let name = format!("{GAME}{word}");
        stands(record)
            .into_iter()
            .find(|(there, ..)| *there == name)
            .map(|(_, at, _)| at)
    };
    let walk = |a: [f32; 2], b: [f32; 2]| walker.to(&walker.from(a), b, 4.5);
    let mut legs: Vec<(u32, Option<f32>)> = Vec::new();
    if let Some(GeneratorKind::Rules(rules)) = record.generators.get(&title).map(|g| &g.kind) {
        for rule in &rules.rules {
            for action in &rule.then {
                let RuleAction::StartTimer(timer) = action else {
                    continue;
                };
                let way = match &rule.when {
                    RuleTrigger::Entered(entered) => {
                        let k: usize = entered.areas[0]
                            .rsplit('_')
                            .next()
                            .and_then(|n| n.parse().ok())
                            .expect("a number");
                        place(&format!("by_bowl_{k}")).zip(place(&format!("by_bowl_{}", k + 1)))
                    }
                    _ => place("start").zip(place("finish")),
                };
                legs.push((timer.seconds, way.and_then(|(a, b)| walk(a, b))));
            }
        }
    }
    for (clock, way) in legs {
        // Five metres a second at a run: a third of the time to spare.
        if way.is_none_or(|way| way / 5.0 * 1.3 > clock as f32) {
            wrong.push(format!("{clock} seconds for {way:?} m"));
        }
    }
    // From gate to gate, none much further about than the straight way.
    let gates: BTreeMap<u32, [f32; 2]> = stands(record)
        .into_iter()
        .filter_map(|(name, at, _)| match &record.generators.get(&name)?.kind {
            GeneratorKind::Zone(zone) => match zone.role {
                ZoneRole::Start => Some((0, at)),
                ZoneRole::Gate => Some((zone.order, at)),
                ZoneRole::Finish => Some((999, at)),
                _ => None,
            },
            _ => None,
        })
        .collect();
    let line: Vec<[f32; 2]> = gates.values().copied().collect();
    for pair in line.windows(2) {
        let straight = apart(pair[0], pair[1]);
        match walk(pair[0], pair[1]) {
            Some(way) if gates.len() == 2 || way < straight * 1.5 + 25.0 => {}
            way => wrong.push(format!("{way:?} m from gate to gate, {straight} m apart")),
        }
    }
    wrong
}

/// Each kind of game, in many worlds, can be walked to its end on the land
/// as it is drawn, and every place to find is got to (`GAMES_WORLDS=300` for more of them, `GAMES_KINDS=1` for
/// every kind in each).
#[test]
fn every_game_can_be_played_to_its_end() {
    use std::sync::atomic::{AtomicU64, Ordering};

    let kinds = std::env::var("GAMES_KINDS").is_ok();
    let worlds = many("GAMES_WORLDS", 12) as u64;
    let of_world = |seed: u64| {
        let mut wrong = Vec::new();
        for (k, &game) in Game::ALL[1..].iter().enumerate() {
            if !kinds && k != seed as usize % 6 {
                continue;
            }
            let record = world(seed, game);
            if !kinds || k == 0 {
                let lost = lost_places(&record);
                wrong.extend(lost.iter().map(|fault| format!("{seed}: {fault}")));
            }
            for fault in faults(&record) {
                wrong.push(format!("{seed} {game:?} {:?}: {fault}", title(&record)));
            }
        }
        wrong
    };
    let next = AtomicU64::new(0);
    let mut wrong: Vec<String> = std::thread::scope(|scope| {
        let hands: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    std::iter::from_fn(|| Some(next.fetch_add(1, Ordering::Relaxed)))
                        .take_while(|&seed| seed < worlds)
                        .flat_map(of_world)
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        let found = hands.into_iter().map(|hand| hand.join().expect("no panic"));
        found.flatten().collect()
    });
    wrong.sort();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The button of the World Editor: a world without its game is the world
/// that never had one, and knows it.
#[test]
fn a_game_is_taken_away_whole() {
    for (seed, game) in [(1, Game::Race), (2, Game::Beacons), (5, Game::Wisp)] {
        let mut record = world(seed, game);
        assert!(record.seeded_game().is_some(), "{seed}");
        assert!(record.take_away_game());
        assert!(record.seeded_game().is_none());
        let mut without = world(seed, Game::None);
        assert!(!without.take_away_game(), "there was none");
        let told = |record: &RoomRecord| serde_json::to_value(record).expect("a record");
        assert_eq!(told(&record), told(&without), "{seed}");
    }
}

/// What an owner has put into a game with pieces of their own is theirs.
#[test]
fn a_game_somebody_built_on_is_not_the_seeds() {
    let mut record = world(1, Game::Race);
    let title = title(&record).expect("a game");
    let rules = record.generators.get_mut(&title).expect("its rules");
    let GeneratorKind::Rules(rules) = &mut rules.kind else {
        panic!("rules")
    };
    rules.rules.push(crate::pds::rules::Rule::new(
        RuleTrigger::VisitBegan(Default::default()),
        vec![RuleAction::Hide(crate::pds::rules::PieceParts {
            piece: "my_dragon".into(),
            ..Default::default()
        })],
    ));
    assert_eq!(record.seeded_game(), None);
}

/// Which games many worlds get when they ask for each, and what they weigh.
#[test]
#[ignore = "a survey to read"]
fn survey_games() {
    let mut got: BTreeMap<String, usize> = BTreeMap::new();
    let (mut most, mut whole) = ((0, 0), 0);
    for seed in 0..many("GAMES_WORLDS", 40) as u64 {
        for game in &Game::ALL[1..] {
            let record = world(seed, *game);
            let Some(name) = title(&record) else {
                println!("{seed} {game:?}: none");
                continue;
            };
            let kind = laid(&record);
            *got.entry(format!("{game:?} asked, {kind:?} laid"))
                .or_default() += 1;
            let (bytes, parts) = weight(&record, &name);
            most = (most.0.max(bytes), most.1.max(parts));
            whole = whole.max(serde_json::to_string(&record).expect("one").len());
        }
    }
    println!("{got:#?}\nat most {most:?} bytes and parts, a record {whole}");
}

/// Which kind of game a world really has, told by its pieces.
fn laid(record: &RoomRecord) -> Game {
    let is = |word: &str| record.generators.contains_key(&format!("{GAME}{word}"));
    let told = [
        ("token", Game::Hunt),
        ("light", Game::Climb),
        ("start", Game::Race),
        ("order", Game::Beacons),
        ("bowl", Game::Flame),
    ];
    let known = told.iter().find(|(word, _)| is(word));
    known.map_or(Game::Wisp, |(_, game)| *game)
}

/// An account of nobody's for each kind of game, whose own world has it: for
/// playing them with the offline agent client.
#[test]
#[ignore = "a list to read"]
fn accounts_with_games() {
    let letters = b"abcdefghijklmnopqrstuvwxyz";
    let mut left: Vec<Game> = Game::ALL[1..].to_vec();
    for k in 0..4000_usize {
        let tail: String = [k / 676, k / 26, k]
            .map(|n| letters[n % 26] as char)
            .iter()
            .collect();
        let did = format!("did:plc:playagame{tail}aaaaaaaaaaaa");
        let seed = crate::seeded::fnv1a_64(&did);
        let Some(crate::seeded::Blueprint::Own(recipe)) =
            Some(crate::seeded::Blueprint::for_seed(seed))
        else {
            continue;
        };
        if let Some(at) = left.iter().position(|&game| game == recipe.game) {
            let record = crate::room::build::build_room_for_did(&did);
            if title(&record).is_none() || laid(&record) != recipe.game {
                continue;
            }
            println!(
                "{:?} {did} {:?} {:?} {:?}",
                recipe.game,
                recipe.theme,
                recipe.land,
                title(&record)
            );
            left.remove(at);
        }
    }
}

/// The walker itself: most of a land is open to it.
#[test]
fn the_walker_walks() {
    let record = world(1, Game::Hunt);
    let walker = Walker::new(&record);
    let land = record.default_landing.as_ref().expect("a landing").pos.0;
    let far = walker.from(land);
    let open = far.iter().filter(|far| far.is_finite()).count();
    assert!(open > 20_000, "{open} steps of the land can be walked to");
    // And not everything is: it would find what stands in the sea.
    assert!(walker.open.iter().any(|open| !open));
    let shut = far.iter().filter(|far| far.is_infinite()).count();
    assert!(shut > 5_000, "{shut} cannot");
}

/// How steep the painted ways and the legs from gate to gate really are, by
/// the kind of land.
#[test]
#[ignore = "a survey to read"]
fn survey_banks() {
    let mut by: BTreeMap<String, [usize; 5]> = BTreeMap::new();
    for seed in 0..many("GAMES_WORLDS", 40) as u64 {
        let record = world(seed, Game::Race);
        let Some(crate::seeded::Blueprint::Own(recipe)) =
            Some(crate::seeded::Blueprint::for_seed(seed))
        else {
            continue;
        };
        let land = crate::terrain::rebuild_terrain_for_record(&record);
        let steep = |a: [f32; 2], b: [f32; 2]| {
            let steps = (apart(a, b) / 2.0).ceil().max(1.0) as usize;
            let h = |k: usize| {
                let t = k as f32 / steps as f32;
                land.world_height_at(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
            };
            let long = apart(a, b) / steps as f32;
            (0..steps)
                .map(|k| (h(k + 1) - h(k)).abs() / long.max(0.5))
                .fold(0.0, f32::max)
        };
        let row = by.entry(format!("{:?}", recipe.land)).or_default();
        row[0] += 1;
        let lines = &crate::pds::find_terrain_config(&record)
            .expect("land")
            .paths
            .lines;
        for line in lines {
            row[1] += 1;
            let worst = line
                .windows(2)
                .map(|two| steep(two[0].0, two[1].0))
                .fold(0.0, f32::max);
            row[2] += usize::from(worst > 0.85);
        }
        let mut gates: Vec<(u32, [f32; 2])> = stands(&record)
            .into_iter()
            .filter_map(|(name, at, _)| {
                let word = &name[GAME.len()..];
                match word {
                    "start" => Some((0, at)),
                    "finish" => Some((999, at)),
                    _ => Some((word.strip_prefix("gate_")?.parse().ok()?, at)),
                }
            })
            .collect();
        gates.sort_by_key(|gate| gate.0);
        for two in gates.windows(2) {
            row[3] += 1;
            let worst = steep(two[0].1, two[1].1);
            if worst > 0.85 {
                row[4] += 1;
                let (from, to) = (two[0].1, two[1].1);
                let walker = Walker::new(&record);
                let walked = walker.to(&walker.from(from), to, 3.0);
                let heights: Vec<i32> = (0..=12)
                    .map(|k| k as f32 / 12.0)
                    .map(|t| [0, 1].map(|i| from[i] + (to[i] - from[i]) * t))
                    .map(|p| (land.world_height_at(p[0], p[1]) * 10.0) as i32)
                    .collect();
                let config = crate::pds::find_terrain_config(&record).expect("land");
                let sea = crate::pds::room::water::room_water_level(&record).unwrap_or(-1e4);
                let read = crate::room::build::walking_probe(config, sea);
                let probed: Vec<i32> = (0..=12)
                    .map(|k| k as f32 / 12.0)
                    .map(|t| [0, 1].map(|i| from[i] + (to[i] - from[i]) * t))
                    .map(|p| (read.height_between(p) * 10.0) as i32)
                    .collect();
                println!("read as {probed:?}");
                println!(
                    "{seed} {:?} gate {} to {}: {worst:.2}, {} m, walked {walked:?}, {from:?} {heights:?}",
                    recipe.land,
                    two[0].0,
                    two[1].0,
                    apart(from, to) as i32,
                );
            }
        }
    }
    println!("worlds, painted lines, too steep of them, legs, too steep of them\n{by:#?}");
}

/// Why the worlds of `GAMES_SEEDS` have the game they have.
#[test]
#[ignore = "a list to read"]
fn why() {
    for seed in std::env::var("GAMES_SEEDS").unwrap_or_default().split(',') {
        let Ok(seed) = seed.parse() else { continue };
        for &game in &Game::ALL[1..] {
            let record = world(seed, game);
            println!("{seed} {game:?} {:?} {:?}", title(&record), faults(&record));
            if game == Game::Hunt {
                let walker = Walker::new(&record);
                let land = record.default_landing.as_ref().expect("a landing").pos.0;
                let home = walker.from(land);
                println!("the arrival {land:?}: # shut, . open, + reached");
                for dz in -20..=20 {
                    let row: String = (-40..=40)
                        .map(|dx| {
                            let p = [land[0] + dx as f32 * 4.0, land[1] + dz as f32 * 4.0];
                            let c = walker.cell(p);
                            match () {
                                () if (dx, dz) == (0, 0) => 'O',
                                () if home[c].is_finite() => '+',
                                () if walker.open[c] => '.',
                                () => '#',
                            }
                        })
                        .collect();
                    println!("{row}");
                }
                for (name, at, _) in stands(&record) {
                    if walker.to(&home, at, 4.5).is_some() {
                        continue;
                    }
                    println!("{name} {at:?}: # shut, . open, + reached");
                    for dz in -14..=14 {
                        let row: String = (-24..=24)
                            .map(|dx| {
                                let p = [at[0] + dx as f32 * 2.0, at[1] + dz as f32 * 2.0];
                                let c = walker.cell(p);
                                match () {
                                    () if (dx, dz) == (0, 0) => 'O',
                                    () if home[c].is_finite() => '+',
                                    () if walker.open[c] => '.',
                                    () => '#',
                                }
                            })
                            .collect();
                        println!("{row}");
                    }
                }
            }
        }
    }
}

/// What is wrong with the places to find of `record`: each is reached, on foot
/// or swimming, and nobody stands in the water there; a cave is asked at its
/// mouth.
fn lost_places(record: &RoomRecord) -> Vec<String> {
    let mut wrong = Vec::new();
    let walker = Walker::of(record, true);
    let land = record.default_landing.as_ref().expect("a landing").pos.0;
    let home = walker.from(land);
    let sea = crate::pds::room::water::room_water_level(record).unwrap_or(-1e4);
    let boards = record.generators.keys();
    let count = boards.filter(|name| name.starts_with("seeded_find_note_"));
    if count.count() < 2 {
        wrong.push("hardly a place to find".to_string());
    }
    for shape in &crate::pds::find_terrain_config(record)
        .expect("land")
        .shapes
    {
        let Some(cave) = shape.piece().filter(|piece| {
            piece.kind == crate::pds::LandShapeKind::Tunnel
                && piece.end == crate::pds::TunnelEnd::Cave
        }) else {
            continue;
        };
        let mouth = cave.points[0].0;
        if walker.to(&home, mouth, 5.0).is_none() {
            wrong.push(format!("nobody gets to the cave at {mouth:?}"));
        }
    }
    for one in &record.placements {
        let Placement::Absolute {
            generator_ref: name,
            transform,
            snap_to_terrain: true,
            ..
        } = one
        else {
            continue;
        };
        let [x, _, z] = transform.translation.0;
        if !name.starts_with("seeded_find_note_") {
            continue;
        }
        if walker.to(&home, [x, z], 9.0).is_none() {
            wrong.push(format!("nobody gets to {name} at {x} {z}"));
        }
        let high = walker.height[walker.cell([x, z])] - sea;
        if high < 0.3 {
            wrong.push(format!("{name} at {x} {z} stands {high} m high"));
        }
    }
    wrong
}
