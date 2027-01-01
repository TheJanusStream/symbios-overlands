//! The lands by the sea and the harbour front on them, over many seeds: what
//! is level is, what is dry is, and one can walk up to it.

use crate::TerrainProbe;
use crate::room::build::{Outline, outline};
use crate::room::land::{Land, apart};
use crate::room::town::Town;
use crate::seeded::Recipe;

struct Laid {
    land: Land,
    probe: TerrainProbe,
    before: Option<TerrainProbe>,
    town: Town,
}

fn lay(seed: u64, lines: &str) -> Laid {
    let recipe = Recipe::for_seed(seed)
        .with(lines)
        .expect("a recipe's lines");
    let Outline {
        land,
        probe,
        before,
        town,
        ..
    } = outline(recipe);
    Laid {
        land,
        probe,
        before,
        town,
    }
}

/// `check` over every one of `worlds`, a few at a time; what it finds wrong.
fn over(worlds: Vec<(u64, String)>, check: impl Fn(&Laid) -> Vec<String> + Sync) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let wrong = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                while let Some((seed, lines)) =
                    worlds.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                {
                    let laid = lay(*seed, lines);
                    let mut found = check(&laid);
                    if seed % 10 == 0 {
                        let again = lay(*seed, lines);
                        if format!("{:?}{:?}", laid.land, laid.town)
                            != format!("{:?}{:?}", again.land, again.town)
                        {
                            found.push("another world the second time".to_string());
                        }
                    }
                    let mut wrong = wrong.lock().expect("no check panics");
                    wrong.extend(found.into_iter().map(|w| format!("{seed}:{lines}: {w}")));
                }
            });
        }
    });
    let mut wrong = wrong.into_inner().expect("no check panics");
    wrong.sort();
    let all = worlds.len();
    assert!(wrong.is_empty(), "of {all} worlds\n{}", wrong.join("\n"));
}

/// How far the ground of the place's seat lies out of level, and how low.
fn seat(laid: &Laid) -> Vec<String> {
    let mut wrong = Vec::new();
    let seat = laid.land.seats[0];
    let water = laid.probe.water_y();
    let cell = laid.probe.cell_size();
    let [hx, hz] = seat.half;
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for i in -6..=6 {
        for j in -6..=6 {
            let p = seat.frame.out([hx * i as f32 / 6.4, hz * j as f32 / 6.4]);
            // Of a place along the water, what lies behind its quay.
            let off =
                |edge: &Vec<[f32; 2]>| edge.iter().map(|&e| apart(e, p)).fold(f32::MAX, f32::min);
            let behind = laid.land.shore.as_ref().is_none_or(|shore| {
                let mid = shore.edge[shore.edge.len() / 2];
                let own = seat.frame.own(p);
                let bow = shore
                    .edge
                    .iter()
                    .map(|&e| seat.frame.own(e))
                    .min_by(|a, b| (a[0] - own[0]).abs().total_cmp(&(b[0] - own[0]).abs()));
                own[1] < bow.map_or(seat.frame.own(mid)[1], |e| e[1])
                    && off(&shore.edge) > 7.0 + cell
                    && off(&shore.edge) < shore.behind - 6.0
            });
            // The way up the landmark's hill starts on it.
            let climbs = laid.land.all_ways().flatten().any(|&w| apart(w, p) < 16.0);
            if behind && !climbs {
                let ground = laid.before.as_ref().unwrap_or(&laid.probe);
                let h = ground.height_between(p) - water;
                low = low.min(h);
                high = high.max(h);
            }
        }
    }
    if low < 1.2 {
        wrong.push(format!("the seat lies {low:.1} m over the sea"));
    }
    if high - low > 1.0 {
        wrong.push(format!("the seat is {:.1} m out of level", high - low));
    }
    wrong
}

/// Whether the land's ways can be walked: to the landmark's hill first.
fn ways(laid: &Laid) -> Vec<String> {
    let mut wrong = Vec::new();
    for way in laid.land.all_ways() {
        for pair in way.windows(2) {
            let long = apart(pair[0], pair[1]);
            let steps = (long / 8.0).ceil().max(1.0) as usize;
            let at = |k: usize| {
                let t = k as f32 / steps as f32;
                [0, 1].map(|i| pair[0][i] + (pair[1][i] - pair[0][i]) * t)
            };
            for k in 0..steps {
                let [a, b] = [at(k), at(k + 1)].map(|p| laid.probe.height_between(p));
                let steep = (b - a).abs() / (long / steps as f32).max(4.0);
                if steep > 0.42 {
                    wrong.push(format!("a way rises {steep:.2}"));
                }
            }
        }
    }
    wrong.truncate(1);
    wrong
}

/// Whether the visitor lands dry, on their feet.
fn landing(laid: &Laid) -> Vec<String> {
    let at = laid.town.arrival.at;
    let over = laid.probe.height_between(at) - laid.probe.water_y();
    let mut wrong = Vec::new();
    if over < 0.5 {
        wrong.push(format!("the visitor lands {over:.1} m over the sea"));
    }
    if laid.town.plots.iter().any(|plot| plot.lot.off(at) < 4.0) {
        wrong.push("the visitor lands in a house".to_string());
    }
    wrong
}

/// The lands themselves, with a place of every kind on them.
fn land(name: &str) {
    let places = [
        "village",
        "main_street",
        "castle",
        "harbour_front",
        "crossroads",
        "camp",
    ];
    let worlds = (0..60)
        .map(|k| {
            let place = places[k as usize % places.len()];
            (700 + k, format!("land={name},place={place}"))
        })
        .collect();
    over(worlds, |laid| {
        let mut wrong = seat(laid);
        wrong.extend(ways(laid));
        if laid.land.shapes.len() > 80 {
            wrong.push(format!("{} shapes", laid.land.shapes.len()));
        }
        wrong
    });
}

#[test]
fn a_harbour_bay_carries_what_stands_on_it() {
    land("harbour");
}

#[test]
fn islands_carry_what_stands_on_them() {
    land("islands");
}

#[test]
fn a_headland_carries_what_stands_on_it() {
    land("headland");
}

/// A harbour front on every land by the sea: dry to land on, houses on it,
/// and something afloat.
#[test]
fn a_harbour_front_is_one_on_every_shore() {
    let lands = ["harbour", "islands", "headland", "crater"];
    let worlds = (0..120)
        .map(|k| {
            let land = lands[k as usize % lands.len()];
            (300 + k, format!("land={land},place=harbour_front"))
        })
        .collect();
    over(worlds, |laid| {
        let mut wrong = landing(laid);
        if laid.town.plots.len() < 6 {
            wrong.push(format!("{} houses", laid.town.plots.len()));
        }
        let kinds = |word: &str| {
            let has = |work: &&crate::room::town::waterside::Work| {
                format!("{:?}", work.piece).starts_with(word)
            };
            laid.town.works.iter().filter(has).count()
        };
        if laid.land.shore.is_some() {
            if kinds("Pier") == 0 {
                wrong.push("no pier".to_string());
            }
            if kinds("Boat") < 3 {
                wrong.push(format!("{} boats", kinds("Boat")));
            }
        }
        wrong
    });
}

/// No world lies level with its sea (#2165): what is within a hand's breadth
/// of the water is the shore, not a plain that flickers through it from afar.
#[test]
fn no_land_lies_level_with_its_sea() {
    const STEPS: usize = 120;
    over(
        (0..64).map(|seed| (seed, String::new())).collect(),
        |laid| {
            let probe = &laid.probe;
            let at = |n: usize| ((n as f32 + 0.5) / STEPS as f32 * 2.0 - 1.0) * probe.half_extent();
            let level = (0..STEPS * STEPS)
                .filter(|n| {
                    let ground = probe.height_between([at(n % STEPS), at(n / STEPS)]);
                    (ground - probe.water_y()).abs() < 0.25
                })
                .count();
            let share = level as f32 / (STEPS * STEPS) as f32;
            if share < 0.045 {
                Vec::new()
            } else {
                vec![format!("{:.1} % of it", share * 100.0)]
            }
        },
    );
}
