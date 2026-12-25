//! What a seeded world's nature says, and which of it a world has: per
//! biome and hour a few [`Wild`] sounds, each a recipe of its own with how
//! far it carries and how long it rests. Where each one stands is worked out
//! beside it, on the world's own ground (`room::heard`).
//!
//! What makes it bearable for an hour, not a minute:
//!
//! - An animal **rests** between two passes, never the same time twice, and
//!   a far caller for a minute or more. Nothing comes back on a beat.
//! - Within a pass it draws from a small repertoire and never says the same
//!   thing twice running.
//! - What does go on without a stop - the sea, insects - loops at a length
//!   of its own, so two of them meet the same way again only after a long
//!   while.
//! - No held tones and no storms: a wind that whines tires sooner than any
//!   other sound (the owner's ear, on the first worlds that had one).

use bevy_symbios_audio::SequenceRecipe;
use rand_chacha::ChaCha8Rng;

use super::kit::{Air, FAR, NEAR, Score, WOOD, When, between, pick, stream, whole};
use super::nature::*;
use crate::seeded_defaults::room::hour::Mood;
use crate::seeded_defaults::scene::{BiomeArchetype, EscalationTier, SceneCharacter};

/// What a sound belongs on: what carries it in the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Perch {
    /// A tree of the world's own stands, or a stone where none grows.
    Tree,
    /// A stone on dry ground.
    Stone,
    /// A stone at the water's edge.
    Shore,
    /// The gulls over the water.
    Flock,
}

/// One of a world's natural sounds.
pub struct Wild {
    /// What it is, in plain words with underscores: the thing that carries
    /// it is named by it, and an owner reads that name in the editor.
    pub name: &'static str,
    pub perch: Perch,
    /// How many places it comes from: the same recipe, each at a moment of
    /// its own.
    pub places: u32,
    /// How far from the landing it stands, the least and the most (m).
    pub away: (f32, f32),
    /// How far off it is heard at its full strength (m).
    pub reach: f32,
    /// How long it is quiet between two passes, the least and the most (s);
    /// none for one that goes on.
    pub rest: Option<(f32, f32)>,
    pub recipe: SequenceRecipe,
}

/// What a world has for its sounds to stand on.
#[derive(Clone, Copy, Debug, Default)]
pub struct Land {
    /// How far off the nearest water's edge lies (m), if any is near.
    pub shore: Option<f32>,
    /// Gulls wheel over it.
    pub gulls: bool,
}

/// Every voice nature has here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Voice {
    Thrush,
    Finch,
    Lark,
    Warbler,
    Dove,
    Cuckoo,
    Woodpecker,
    Motmot,
    Oropendola,
    Parrots,
    Cicadas,
    Crickets,
    Frogs,
    Owl,
    Nightjar,
    Ravens,
    Hawk,
    Gulls,
    Piper,
    Loon,
    Howlers,
    Lions,
    Coyotes,
    Wolves,
    Bittern,
    Surf,
    Lapping,
    HollowWind,
    Creaking,
    Pebbles,
    Ice,
    Rumble,
    Steam,
    Drips,
    Marmots,
}

/// How far off the water may lie for its waves to be among a world's sounds
/// (m).
const SURF_WITHIN: f32 = 170.0;
/// As far for still water lapping at a stone.
const LAPPING_WITHIN: f32 = 60.0;

/// A biome's voices at an hour: those it always has, and those the seed
/// draws from.
fn voices_of(biome: BiomeArchetype, dark: bool) -> (&'static [Voice], &'static [Voice]) {
    use BiomeArchetype::*;
    use Voice::*;
    match (biome, dark) {
        (Lush, false) => (
            &[Thrush, Finch],
            &[Dove, Woodpecker, Cuckoo, Warbler, Creaking],
        ),
        (TemperateForest, false) => (
            &[Thrush, Creaking],
            &[Woodpecker, Finch, Cuckoo, Dove, Ravens],
        ),
        (Lush | TemperateForest, true) => (&[Crickets, Owl], &[Nightjar, Creaking, Wolves]),
        (Jungle, false) => (
            &[Cicadas, Motmot, Oropendola],
            &[Parrots, Thrush, Howlers, Drips],
        ),
        (Jungle, true) => (&[Crickets, Frogs], &[Owl, Howlers, Drips, Nightjar]),
        (Meadow, false) => (&[Lark, Finch], &[Cuckoo, Warbler, Crickets, Dove, Ravens]),
        (Meadow, true) => (&[Crickets, Owl], &[Nightjar, Frogs, Wolves]),
        (Savanna, false) => (&[Dove, Cicadas], &[Finch, Hawk, Warbler, HollowWind]),
        (Savanna, true) => (&[Crickets, Lions], &[Nightjar, Owl, Coyotes]),
        (Arid, false) => (
            &[Dove, HollowWind],
            &[Finch, Hawk, Ravens, Cicadas, Pebbles],
        ),
        (Arid, true) => (&[Crickets, Coyotes], &[Owl, HollowWind, Nightjar]),
        (Badlands, false) => (&[Ravens, HollowWind, Pebbles], &[Hawk, Finch, Dove]),
        (Badlands, true) => (&[Coyotes, HollowWind], &[Crickets, Owl, Pebbles]),
        (Alpine, false) => (&[Marmots, Hawk, Pebbles], &[Ravens, Finch, HollowWind]),
        (Alpine, true) => (&[Wolves, HollowWind], &[Owl, Pebbles, Creaking]),
        (Boreal, false) => (&[Finch, Ravens, Creaking], &[Woodpecker, Thrush, Hawk]),
        (Boreal, true) => (&[Wolves, Owl, Creaking], &[Loon, HollowWind]),
        (Tundra, false) => (&[Ravens, HollowWind, Warbler], &[Hawk, Ice, Piper]),
        (Tundra, true) => (&[Wolves, HollowWind], &[Ice, Owl]),
        (Glacial, false) => (&[Ice, HollowWind, Drips], &[Ravens, Pebbles, Rumble]),
        (Glacial, true) => (&[Ice, HollowWind], &[Wolves, Rumble, Drips]),
        (Volcanic, false) => (&[Rumble, Steam, Pebbles], &[Ravens, HollowWind, Hawk]),
        (Volcanic, true) => (&[Rumble, Steam], &[Pebbles, HollowWind, Owl]),
        (Coastal, false) => (&[Piper, Warbler], &[Finch, Dove, Ravens, Drips]),
        (Coastal, true) => (&[Crickets, Loon], &[Owl, Frogs, Nightjar]),
        (Wetland, false) => (&[Warbler, Frogs, Bittern], &[Dove, Piper, Ravens, Drips]),
        (Wetland, true) => (&[Frogs, Crickets], &[Bittern, Loon, Owl, Drips]),
    }
}

/// The sounds of nature in the world of `seed` standing in `mood` on `land`.
pub fn of(scene: &SceneCharacter, seed: u64, mood: Mood, land: Land) -> Vec<Wild> {
    let mut rng = stream(seed, "wild");
    let (always, drawn) = voices_of(scene.biome, mood.is_dark());
    // What lives by the water needs some.
    let shore = land.shore.is_some();
    let lives = |voice: &Voice| shore || voice.stance().1.perch != Perch::Shore;
    let here = |voices: &[Voice]| voices.iter().copied().filter(lives).collect::<Vec<_>>();
    let mut voices = here(always);
    if scene.escalation_tier() == EscalationTier::Conflict {
        // Where there is fighting little sings, and something falls far off.
        voices.truncate(2);
        voices.push(Voice::Rumble);
    } else {
        let mut left = here(drawn);
        for _ in 0..whole(&mut rng, 1, 2).min(left.len() as i32) {
            voices.push(left.remove(whole(&mut rng, 0, left.len() as i32 - 1) as usize));
        }
        // Insects begin while the sun still stands low over warm land.
        if mood == Mood::Golden
            && voices_of(scene.biome, true).0.contains(&Voice::Crickets)
            && !voices.contains(&Voice::Crickets)
        {
            voices.push(Voice::Crickets);
        }
    }
    if land.gulls && !mood.is_dark() {
        voices.push(Voice::Gulls);
    }
    // The sea breaks on a shore; a marsh's water and a small pond's only laps.
    let still = scene.biome == BiomeArchetype::Wetland;
    if !still && land.shore.is_some_and(|away| away <= SURF_WITHIN) {
        voices.push(Voice::Surf);
    } else if land.shore.is_some_and(|away| away <= LAPPING_WITHIN) {
        voices.push(Voice::Lapping);
    }
    voices.into_iter().map(|voice| voice.write(seed)).collect()
}

/// How a voice stands in a world: all of [`Wild`] but its name and recipe.
struct Stands {
    perch: Perch,
    places: u32,
    away: (f32, f32),
    reach: f32,
    rest: Option<(f32, f32)>,
}

fn stands(perch: Perch, away: (f32, f32), reach: f32, rest: (f32, f32)) -> Stands {
    Stands {
        perch,
        places: 1,
        away,
        reach,
        rest: Some(rest),
    }
}

/// A sound that goes on without a rest, from `places` places.
fn goes_on(perch: Perch, places: u32, away: (f32, f32), reach: f32) -> Stands {
    Stands {
        perch,
        places,
        away,
        reach,
        rest: None,
    }
}

impl Voice {
    /// The name its carrier goes by, how it stands, and how many decibels
    /// over its instruments' own level it is written: so that each is heard
    /// at the landing about as loud as it would be, the near ones first
    /// (`the_loudest_moment_of_each_voice_is_where_it_should_be` holds it).
    fn stance(self) -> (&'static str, Stands, f32) {
        use Perch::*;
        match self {
            Voice::Thrush => ("thrush", stands(Tree, (17.0, 28.0), 12.0, (5.0, 18.0)), 3.0),
            Voice::Finch => ("finch", stands(Tree, (17.0, 32.0), 12.0, (8.0, 24.0)), 5.0),
            Voice::Lark => ("lark", stands(Stone, (30.0, 50.0), 20.0, (9.0, 26.0)), 3.0),
            Voice::Warbler => (
                "warbler",
                stands(Tree, (18.0, 34.0), 11.0, (8.0, 25.0)),
                3.0,
            ),
            Voice::Dove => ("dove", stands(Tree, (22.0, 45.0), 16.0, (14.0, 45.0)), -0.5),
            Voice::Cuckoo => (
                "cuckoo",
                stands(Tree, (70.0, 130.0), 45.0, (25.0, 75.0)),
                6.0,
            ),
            Voice::Woodpecker => (
                "woodpecker",
                stands(Tree, (35.0, 80.0), 25.0, (14.0, 50.0)),
                5.5,
            ),
            Voice::Motmot => ("motmot", stands(Tree, (24.0, 45.0), 16.0, (8.0, 26.0)), 3.0),
            Voice::Oropendola => (
                "oropendola",
                stands(Tree, (28.0, 60.0), 20.0, (9.0, 30.0)),
                2.5,
            ),
            Voice::Parrots => (
                "parrots",
                stands(Tree, (20.0, 45.0), 16.0, (14.0, 45.0)),
                6.5,
            ),
            Voice::Cicadas => ("cicadas", goes_on(Tree, 2, (20.0, 45.0), 15.0), -0.5),
            Voice::Crickets => ("crickets", goes_on(Stone, 3, (16.0, 28.0), 10.0), 2.5),
            Voice::Frogs => (
                "frogs",
                {
                    let mut frogs = stands(Shore, (16.0, 90.0), 18.0, (3.0, 14.0));
                    frogs.places = 2;
                    frogs
                },
                8.5,
            ),
            Voice::Owl => ("owl", stands(Tree, (30.0, 60.0), 22.0, (18.0, 60.0)), -0.5),
            Voice::Nightjar => (
                "nightjar",
                stands(Stone, (45.0, 85.0), 25.0, (25.0, 80.0)),
                3.0,
            ),
            Voice::Ravens => (
                "ravens",
                stands(Tree, (35.0, 80.0), 28.0, (16.0, 60.0)),
                11.0,
            ),
            Voice::Hawk => (
                "hawk",
                stands(Stone, (90.0, 160.0), 60.0, (30.0, 100.0)),
                6.0,
            ),
            Voice::Gulls => ("gulls", stands(Flock, (0.0, 0.0), 60.0, (8.0, 26.0)), 7.0),
            Voice::Piper => (
                "shore_birds",
                stands(Shore, (20.0, 120.0), 22.0, (12.0, 45.0)),
                4.5,
            ),
            Voice::Loon => (
                "loon",
                stands(Shore, (40.0, 220.0), 60.0, (35.0, 110.0)),
                1.5,
            ),
            Voice::Howlers => (
                "howlers",
                stands(Tree, (110.0, 180.0), 60.0, (50.0, 160.0)),
                6.5,
            ),
            Voice::Lions => (
                "lions",
                stands(Stone, (120.0, 190.0), 70.0, (50.0, 160.0)),
                7.5,
            ),
            Voice::Coyotes => (
                "coyotes",
                {
                    let mut coyotes = stands(Stone, (120.0, 200.0), 80.0, (45.0, 140.0));
                    coyotes.places = 2;
                    coyotes
                },
                2.0,
            ),
            Voice::Wolves => (
                "wolves",
                {
                    let mut wolves = stands(Stone, (130.0, 210.0), 85.0, (60.0, 180.0));
                    wolves.places = 2;
                    wolves
                },
                -0.5,
            ),
            Voice::Bittern => (
                "bittern",
                stands(Shore, (30.0, 140.0), 45.0, (22.0, 70.0)),
                0.5,
            ),
            Voice::Surf => ("surf", goes_on(Shore, 2, (0.0, SURF_WITHIN), 55.0), -5.5),
            Voice::Lapping => (
                "lapping_water",
                goes_on(Shore, 1, (0.0, LAPPING_WITHIN), 12.0),
                0.5,
            ),
            Voice::HollowWind => (
                "wind_in_the_rocks",
                stands(Stone, (30.0, 70.0), 24.0, (12.0, 45.0)),
                8.5,
            ),
            Voice::Creaking => (
                "creaking_tree",
                stands(Tree, (17.0, 30.0), 10.0, (12.0, 45.0)),
                13.5,
            ),
            Voice::Pebbles => (
                "pebbles",
                stands(Stone, (18.0, 45.0), 12.0, (15.0, 60.0)),
                5.0,
            ),
            Voice::Ice => ("ice", stands(Stone, (40.0, 110.0), 45.0, (18.0, 70.0)), 5.5),
            Voice::Rumble => (
                "rumble",
                stands(Stone, (140.0, 210.0), 90.0, (40.0, 130.0)),
                -3.5,
            ),
            Voice::Steam => ("steam", stands(Stone, (20.0, 45.0), 16.0, (6.0, 24.0)), 4.0),
            Voice::Drips => ("drips", stands(Stone, (16.0, 24.0), 9.0, (3.0, 12.0)), 5.5),
            Voice::Marmots => (
                "marmots",
                stands(Stone, (35.0, 80.0), 30.0, (18.0, 60.0)),
                6.5,
            ),
        }
    }

    fn write(self, seed: u64) -> Wild {
        let (name, stands, louder) = self.stance();
        let mut rng = stream(seed, name);
        let (mut score, beats) = self.score(&mut rng);
        score.louder(louder);
        Wild {
            name,
            perch: stands.perch,
            places: stands.places,
            away: stands.away,
            reach: stands.reach,
            rest: stands.rest,
            recipe: match beats {
                Some(beats) => score.looped(beats),
                None => score.once(),
            },
        }
    }

    /// What it says, in seconds, and how long its loop is where it goes on.
    fn score(self, rng: &mut ChaCha8Rng) -> (Score, Option<f32>) {
        let r = rng;
        match self {
            Voice::Thrush => {
                let base = between(r, (0.9, 1.12));
                (songs(r, base, 6, (3.0, 7.5), WOOD), None)
            }
            Voice::Lark => {
                let base = between(r, (1.45, 1.7));
                (
                    songs(
                        r,
                        base,
                        7,
                        (0.7, 2.0),
                        Air {
                            dull_hz: 4_600.0,
                            room: 0.4,
                            wet: 0.12,
                        },
                    ),
                    None,
                )
            }
            Voice::Warbler => {
                let base = between(r, (1.25, 1.5));
                (songs(r, base, 5, (2.0, 6.0), WOOD), None)
            }
            Voice::Finch => (finch(r), None),
            Voice::Dove => (dove(r), None),
            Voice::Cuckoo => (cuckoo(r), None),
            Voice::Woodpecker => (woodpecker(r), None),
            Voice::Motmot => (motmot(r), None),
            Voice::Oropendola => (oropendola(r), None),
            Voice::Parrots => (parrots(r), None),
            Voice::Cicadas => {
                let beats = *pick(r, &[41.0, 47.0, 53.0]);
                (cicada_swells(r, beats), Some(beats))
            }
            Voice::Crickets => {
                let beats = *pick(r, &[11.0, 13.0, 17.0]);
                (chirps(r, beats), Some(beats))
            }
            Voice::Frogs => (frogs(r), None),
            Voice::Owl => (owl(r), None),
            Voice::Nightjar => (nightjar(r), None),
            Voice::Ravens => (ravens(r), None),
            Voice::Hawk => (hawk(r), None),
            Voice::Gulls => (gulls(r), None),
            Voice::Piper => (pipers(r), None),
            Voice::Loon => (loon(r), None),
            Voice::Howlers => (roars(r, 1.0), None),
            Voice::Lions => (roars(r, 0.62), None),
            Voice::Coyotes => (coyotes(r), None),
            Voice::Wolves => (wolves(r), None),
            Voice::Bittern => (bittern(r), None),
            Voice::Surf => {
                let beats = *pick(r, &[47.0, 53.0, 59.0]);
                (surf(r, beats), Some(beats))
            }
            Voice::Lapping => {
                let beats = *pick(r, &[19.0, 23.0, 29.0]);
                (lapping(r, beats), Some(beats))
            }
            Voice::HollowWind => (hollow_wind(r), None),
            Voice::Creaking => (creaking(r), None),
            Voice::Pebbles => (pebbles(r), None),
            Voice::Ice => (ice_cracks(r), None),
            Voice::Rumble => (rumbles(r), None),
            Voice::Steam => (steam_puffs(r), None),
            Voice::Drips => (drips(r), None),
            Voice::Marmots => (marmots(r), None),
        }
    }
}

/// A sound's own noise, drawn from its stream.
fn grain_of(r: &mut ChaCha8Rng) -> u32 {
    whole(r, 1, i32::MAX - 1) as u32
}

/// A songbird: a repertoire of its own, `passes` songs of it and never the
/// same twice running, `gap` seconds between them.
fn songs(r: &mut ChaCha8Rng, base: f32, passes: i32, gap: (f32, f32), air: Air) -> Score {
    let mut s = Score::seconds();
    s.voice("up", whistle(0.22, 0.16, None, air));
    s.voice("down", whistle(-0.2, 0.2, None, air));
    s.voice("flat", whistle(0.015, 0.3, None, air));
    s.voice("trill", whistle(-0.06, 0.4, Some((24.0, 0.045)), air));
    // A thrush keeps near simple ratios, which is why it sounds like song.
    const NOTES: [f32; 6] = [0.75, 0.9, 1.0, 1.125, 1.25, 1.5];
    let mut repertoire = Vec::new();
    for _ in 0..4 {
        let mut song = Vec::new();
        for k in 0..whole(r, 3, 5) {
            let id = *pick(
                r,
                if k > 2 {
                    &["trill", "up", "down"]
                } else {
                    &["flat", "flat", "up", "down"]
                },
            );
            let held = match id {
                "flat" => (0.16, 0.34),
                "trill" => (0.25, 0.45),
                _ => (0.09, 0.18),
            };
            // To a fiftieth, so that notes alike are baked once.
            let held = libm::roundf(between(r, held) * 50.0) / 50.0;
            song.push((id, *pick(r, &NOTES), held, between(r, (0.03, 0.12))));
        }
        repertoire.push(song);
    }
    let mut t = 0.1;
    let mut last = usize::MAX;
    for _ in 0..passes {
        let mut k = whole(r, 0, 3) as usize;
        if k == last {
            k = (k + 1) % repertoire.len();
        }
        last = k;
        let loud = between(r, (0.55, 1.0));
        for &(id, note, held, after) in &repertoire[k] {
            let loud = loud * if id == "trill" { 0.5 } else { 0.8 };
            s.at(id, When(t, held, 0.9), loud, base * note);
            t += held + after;
        }
        t += between(r, gap);
    }
    s
}

/// A finch: one falling rattle with a flourish, nearly the same each time,
/// which is how finches are.
fn finch(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice("chip", whistle(-0.24, 0.06, None, WOOD));
    s.voice("end", whistle(0.3, 0.13, None, WOOD));
    let base = between(r, (1.4, 1.65));
    let mut t = 0.1;
    for _ in 0..whole(r, 2, 3) {
        let loud = between(r, (0.5, 0.9));
        let n = whole(r, 9, 12);
        let mut f = 1.62f32;
        for k in 0..n {
            let swell = 0.4 + 0.5 * k as f32 / n as f32;
            s.at(
                "chip",
                When(t, 0.05, 0.5),
                loud * swell,
                base * libm::roundf(f * 50.0) / 50.0,
            );
            t += 0.15 - 0.006 * k as f32;
            f *= if k == n / 2 { 0.86 } else { 0.985 };
        }
        s.at("end", When(t + 0.02, 0.12, 0.5), loud, base * 1.05);
        s.at("chip", When(t + 0.18, 0.05, 0.5), loud * 0.8, base * 1.3);
        t += between(r, (5.0, 10.0));
    }
    s
}

/// A dove: a soft phrase of three or five low notes, said a few times.
fn dove(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice("coo", whistle(-0.04, 0.3, None, WOOD));
    let base = between(r, (0.23, 0.28));
    let phrase: &[(f32, f32)] = pick::<&[(f32, f32)]>(
        r,
        &[
            &[(0.0, 0.22), (0.38, 0.5), (1.05, 0.3)],
            &[
                (0.0, 0.2),
                (0.34, 0.45),
                (0.95, 0.22),
                (1.3, 0.22),
                (1.62, 0.34),
            ],
        ],
    );
    let mut t = 0.1;
    for _ in 0..whole(r, 3, 5) {
        for (k, &(at, held)) in phrase.iter().enumerate() {
            let loud = if k == 1 { 0.9 } else { 0.6 };
            s.at(
                "coo",
                When(t + at, held, 1.0),
                loud,
                base * if k == 1 { 1.06 } else { 1.0 },
            );
        }
        t += between(r, (2.4, 2.9));
    }
    s
}

/// A cuckoo a wood away: two notes, a falling third, a handful of times.
fn cuckoo(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice("call", whistle(-0.02, 0.2, None, FAR));
    let base = between(r, (0.31, 0.35));
    for k in 0..whole(r, 4, 8) {
        let t = 0.1 + 1.28 * k as f32;
        s.at("call", When(t, 0.17, 1.8), 0.9, base * 1.2);
        s.at("call", When(t + 0.42, 0.24, 1.8), 0.8, base);
    }
    s
}

/// A woodpecker: two or three short rolls on a dry trunk, slowing and
/// fading.
fn woodpecker(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    let f = between(r, (520.0, 760.0));
    s.voice("tap", struck(f, HOLLOW_WOOD, Some((0.7, 1_900.0)), WOOD));
    let mut t = 0.05;
    for _ in 0..whole(r, 2, 3) {
        let n = whole(r, 11, 17);
        for k in 0..n {
            let along = k as f32 / n as f32;
            s.at("tap", When(t, 0.03, 0.4), 0.9 - 0.65 * along, 1.0);
            t += 0.047 + 0.02 * along;
        }
        t += between(r, (4.0, 9.0));
    }
    s
}

/// A motmot: two or three low hoots, far apart.
fn motmot(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice("hoot", whistle(-0.04, 0.3, None, WOOD));
    let base = between(r, (0.18, 0.23));
    let mut t = 0.1;
    for _ in 0..whole(r, 2, 4) {
        for k in 0..whole(r, 2, 3) {
            s.at("hoot", When(t, 0.24, 1.6), 0.8 - 0.1 * k as f32, base);
            t += 0.55;
        }
        t += between(r, (4.0, 9.0));
    }
    s
}

/// An oropendola: a gurgle that climbs and tips over into one long note.
fn oropendola(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice("gurgle", whistle(0.5, 0.05, None, WOOD));
    s.voice("tip", whistle(-0.45, 0.32, None, WOOD));
    let mut t = 0.1;
    for _ in 0..whole(r, 2, 3) {
        let base = between(r, (0.9, 1.1));
        for k in 0..11 {
            let step = [0.28, 0.42][k % 2] * (1.0 + 0.05 * k as f32);
            s.at(
                "gurgle",
                When(t, 0.05, 1.4),
                0.25 + 0.05 * k as f32,
                base * step,
            );
            t += 0.105 - 0.005 * k as f32;
        }
        s.at("tip", When(t + 0.05, 0.3, 1.4), 0.8, base * 0.95);
        t += between(r, (7.0, 14.0));
    }
    s
}

/// Parrots passing the time of day: short bursts of squawks.
fn parrots(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice("squawk", gull(WOOD));
    let mut t = 0.1;
    for _ in 0..whole(r, 2, 4) {
        for k in 0..whole(r, 2, 5) {
            let pitch = 1.5 + 0.06 * (k % 2) as f32;
            s.at("squawk", When(t, 0.08, 1.2), between(r, (0.4, 0.9)), pitch);
            t += 0.19;
        }
        t += between(r, (1.0, 6.0));
    }
    s
}

/// Cicadas swelling and dying down, one long and one short time a loop.
fn cicada_swells(r: &mut ChaCha8Rng, beats: f32) -> Score {
    let mut s = Score::seconds();
    let (band, rate) = (between(r, (3_500.0, 4_500.0)), between(r, (36.0, 46.0)));
    s.voice("cicadas", cicadas(grain_of(r), band, rate));
    s.at("cicadas", When(0.0, beats * 0.42, 5.0), 0.8, 1.0);
    s.at("cicadas", When(beats * 0.6, beats * 0.2, 5.0), 0.5, 1.0);
    s
}

/// One cricket: chirps at its own pace, uneven, and now and then it holds
/// its breath.
fn chirps(r: &mut ChaCha8Rng, beats: f32) -> Score {
    let mut s = Score::seconds();
    s.voice("chirp", cricket(between(r, (3_300.0, 4_000.0)), 31.0));
    let step = between(r, (0.62, 0.95));
    let mut t = 0.1;
    while t + 0.4 < beats {
        if whole(r, 0, 6) > 0 {
            s.at("chirp", When(t, 0.129, 0.05), between(r, (0.6, 1.0)), 1.0);
        }
        t += step * between(r, (0.96, 1.04));
    }
    s
}

/// Frogs by the water: a few croaks from one, an answer lower or higher.
fn frogs(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice(
        "frog",
        frog(Air {
            dull_hz: 4_200.0,
            room: 0.5,
            wet: 0.18,
        }),
    );
    let throats = [between(r, (0.8, 0.95)), between(r, (1.1, 1.35))];
    let mut t = 0.05;
    for turn in 0..whole(r, 3, 6) {
        let pitch = throats[turn as usize % 2];
        for _ in 0..whole(r, 2, 5) {
            s.at("frog", When(t, 0.2, 0.7), between(r, (0.4, 1.0)), pitch);
            t += between(r, (0.36, 0.5));
        }
        t += between(r, (0.5, 3.5));
    }
    s
}

/// An owl: two short hoots and a long one, or one long alone.
fn owl(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    let night = Air {
        dull_hz: 2_400.0,
        room: 0.85,
        wet: 0.36,
    };
    s.voice("hoot", whistle(-0.05, 0.4, None, night));
    let base = between(r, (0.165, 0.2));
    let mut t = 0.1;
    for _ in 0..whole(r, 1, 3) {
        if whole(r, 0, 3) > 0 {
            s.at("hoot", When(t, 0.2, 2.0), 0.6, base);
            s.at("hoot", When(t + 0.5, 0.2, 2.0), 0.6, base);
            t += 1.1;
        }
        s.at("hoot", When(t, 0.55, 2.4), 0.85, base);
        t += between(r, (6.0, 12.0));
    }
    s
}

/// A nightjar's churr, far over the ground: a dry purr that shifts its note
/// once, and stops.
fn nightjar(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice("churr", cricket(between(r, (1_450.0, 1_800.0)), 26.0));
    let mut t = 0.1;
    for k in 0..whole(r, 2, 4) {
        let held = libm::roundf(between(r, (1.5, 4.0)) * 10.0) / 10.0;
        s.at("churr", When(t, held, 0.1), 0.8, [1.0, 0.9][k as usize % 2]);
        t += held + if k % 2 == 1 { 0.6 } else { 0.05 };
    }
    s
}

/// Ravens: one says two or three croaks, now and then another answers.
fn ravens(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice(
        "croak",
        raven(Air {
            dull_hz: 2_800.0,
            room: 0.75,
            wet: 0.28,
        }),
    );
    let mut t = 0.1;
    for bird in 0..whole(r, 1, 3) {
        let pitch = [1.0, 1.14, 0.92][bird as usize];
        for _ in 0..whole(r, 2, 4) {
            s.at("croak", When(t, 0.22, 1.4), between(r, (0.55, 1.0)), pitch);
            t += between(r, (0.5, 0.72));
        }
        t += between(r, (1.5, 5.0));
    }
    s
}

/// A hawk high over the land: one falling cry, sometimes a second.
fn hawk(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice("cry", whistle(-0.3, 0.9, Some((31.0, 0.02)), FAR));
    let pitch = between(r, (1.25, 1.45));
    let mut t = 0.1;
    for k in 0..whole(r, 1, 2) {
        s.at("cry", When(t, 0.8, 2.4), 0.9 - 0.2 * k as f32, pitch);
        t += between(r, (2.5, 5.0));
    }
    s
}

/// Gulls: a long cry and a run of short ones after it, falling.
fn gulls(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice(
        "cry",
        gull(Air {
            dull_hz: 2_600.0,
            room: 0.7,
            wet: 0.24,
        }),
    );
    let mut t = 0.1;
    for _ in 0..whole(r, 2, 3) {
        let (pitch, loud) = (between(r, (0.88, 1.1)), between(r, (0.4, 1.0)));
        for k in 0..whole(r, 2, 6) {
            let (held, pitch, step) = if k == 0 {
                (0.5, pitch, 0.72)
            } else {
                (
                    0.24,
                    pitch * (1.06 - 0.02 * k as f32),
                    between(r, (0.36, 0.46)),
                )
            };
            s.at(
                "cry",
                When(t, held, 1.6),
                loud * (1.0 - 0.08 * k as f32),
                pitch,
            );
            t += step;
        }
        t += between(r, (3.0, 9.0));
    }
    s
}

/// Small birds at the water's edge: thin pipes in quick runs.
fn pipers(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice(
        "pipe",
        whistle(
            0.1,
            0.09,
            None,
            Air {
                dull_hz: 4_200.0,
                room: 0.5,
                wet: 0.16,
            },
        ),
    );
    let base = between(r, (1.1, 1.3));
    let mut t = 0.1;
    for _ in 0..whole(r, 2, 4) {
        let n = whole(r, 3, 8);
        for k in 0..n {
            let loud = 0.45 + 0.4 * k as f32 / n as f32;
            s.at(
                "pipe",
                When(t, 0.09, 0.7),
                loud,
                base * (1.0 + 0.02 * k as f32),
            );
            t += 0.21 - 0.008 * k as f32;
        }
        t += between(r, (2.0, 7.0));
    }
    s
}

/// A loon on dark water: up a fourth, held, and down again.
fn loon(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice("rise", whistle(0.3, 0.35, None, FAR));
    s.voice("held", whistle(-0.03, 1.2, None, FAR));
    let base = between(r, (0.33, 0.38));
    let mut t = 0.1;
    for _ in 0..whole(r, 1, 2) {
        s.at("rise", When(t, 0.42, 2.0), 0.7, base);
        s.at("held", When(t + 0.4, 1.3, 3.0), 0.9, base * 1.3);
        t += between(r, (5.0, 9.0));
    }
    s
}

/// Howling monkeys, or lions at `pitch` under them: two or three swells.
fn roars(r: &mut ChaCha8Rng, pitch: f32) -> Score {
    let mut s = Score::seconds();
    s.voice(
        "roar",
        roar(Air {
            dull_hz: 1_500.0,
            room: 0.9,
            wet: 0.45,
        }),
    );
    let mut t = 0.1;
    for k in 0..whole(r, 2, 3) {
        let held = [3.4, 2.4, 1.6][k as usize];
        s.at(
            "roar",
            When(t, held, 5.0),
            0.9 - 0.2 * k as f32,
            pitch * [1.0, 1.08, 0.95][k as usize],
        );
        t += held + between(r, (1.0, 3.0));
    }
    s
}

/// Coyotes: a howl or two, then yips.
fn coyotes(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice("howl", howl(0.7, FAR));
    s.voice("yip", howl(0.12, FAR));
    let pitch = between(r, (0.9, 1.05));
    let mut t = 0.1;
    for _ in 0..whole(r, 1, 2) {
        s.at("howl", When(t, 2.6, 4.5), 0.85, pitch);
        t += between(r, (4.0, 7.0));
    }
    for k in 0..whole(r, 0, 5) {
        let pitch = pitch * (1.25 + 0.05 * (k % 2) as f32);
        s.at("yip", When(t, 0.12, 3.0), 0.5 - 0.05 * k as f32, pitch);
        t += 0.33;
    }
    s
}

/// Wolves: one long low howl, and another that comes in over it.
fn wolves(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice("howl", howl(1.1, FAR));
    let pitch = between(r, (0.6, 0.72));
    s.at("howl", When(0.1, 4.2, 5.0), 0.9, pitch);
    if whole(r, 0, 2) > 0 {
        let t = between(r, (2.6, 4.4));
        s.at(
            "howl",
            When(t, 3.4, 5.0),
            0.6,
            pitch * between(r, (1.12, 1.2)),
        );
    }
    s
}

/// A bittern in the reeds: a breath over a bottle, three to five times.
fn bittern(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice(
        "boom",
        whistle(
            -0.06,
            0.4,
            None,
            Air {
                dull_hz: 900.0,
                room: 0.7,
                wet: 0.3,
            },
        ),
    );
    let base = between(r, (0.075, 0.09));
    for k in 0..whole(r, 3, 5) {
        s.at("boom", When(0.1 + 2.1 * k as f32, 0.55, 1.6), 0.9, base);
    }
    s
}

/// Waves on a shore: every one its own size, in sets, and a lull after the
/// largest.
fn surf(r: &mut ChaCha8Rng, beats: f32) -> Score {
    let mut s = Score::seconds();
    let air = Air {
        dull_hz: 2_600.0,
        room: 0.5,
        wet: 0.12,
    };
    for id in ["a", "b", "c"] {
        s.voice(id, wave(grain_of(r), air));
    }
    let mut t = 0.5;
    let mut k = 0;
    while t < beats {
        let set = [0.45, 0.6, 0.85, 1.0, 0.5][k % 5];
        let loud = set * between(r, (0.8, 1.0));
        s.at(
            ["a", "b", "c"][k % 3],
            When(t, between(r, (2.2, 3.4)), 5.0),
            loud,
            1.0,
        );
        t += between(r, (4.3, 6.6)) + if k % 5 == 4 { 3.0 } else { 0.0 };
        k += 1;
    }
    s
}

/// Still water against a stone, at uneven times.
fn lapping(r: &mut ChaCha8Rng, beats: f32) -> Score {
    let mut s = Score::seconds();
    for id in ["a", "b", "c"] {
        s.voice(id, lap(grain_of(r), NEAR));
    }
    let mut t = 0.2;
    while t < beats {
        let id = *pick(r, &["a", "b", "c"]);
        s.at(id, When(t, 0.35, 0.8), between(r, (0.25, 0.9)), 1.0);
        t += between(r, (0.5, 2.4));
    }
    s
}

/// Wind over an edge: a breath or two of a hollow note.
fn hollow_wind(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    let band = between(r, (240.0, 430.0));
    let air = Air {
        dull_hz: 1_800.0,
        room: 0.8,
        wet: 0.3,
    };
    s.voice("a", moan(grain_of(r), band, air));
    s.voice("b", moan(grain_of(r), band * 1.21, air));
    let mut t = 0.1;
    for k in 0..whole(r, 2, 3) {
        let held = between(r, (2.5, 5.0));
        s.at(
            ["a", "b"][k as usize % 2],
            When(t, held, 4.0),
            between(r, (0.4, 0.9)),
            1.0,
        );
        t += held + between(r, (1.0, 5.0));
    }
    s
}

/// A tree working in the wind: a few slow creaks.
fn creaking(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    let f = between(r, (190.0, 300.0));
    s.voice("out", creak(f, 0.3, 0.6, WOOD));
    s.voice("back", creak(f * 0.88, -0.2, 0.75, WOOD));
    let mut t = 0.1;
    for _ in 0..whole(r, 2, 4) {
        s.at("out", When(t, 0.6, 1.0), between(r, (0.3, 0.8)), 1.0);
        s.at(
            "back",
            When(t + between(r, (0.9, 1.4)), 0.75, 1.0),
            between(r, (0.25, 0.6)),
            1.0,
        );
        t += between(r, (3.0, 7.0));
    }
    s
}

/// A few pebbles coming down a slope.
fn pebbles(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    let f = between(r, (1_100.0, 1_600.0));
    s.voice(
        "stone",
        struck(
            f,
            PEBBLE,
            Some((0.4, 2_600.0)),
            Air {
                dull_hz: 5_200.0,
                room: 0.6,
                wet: 0.2,
            },
        ),
    );
    let mut t = 0.05;
    for _ in 0..whole(r, 1, 2) {
        let n = whole(r, 5, 11);
        for k in 0..n {
            let pitch = libm::roundf(between(r, (0.75, 1.3)) * 20.0) / 20.0;
            let loud = between(r, (0.3, 1.0)) * (1.0 - 0.6 * k as f32 / n as f32);
            s.at("stone", When(t, 0.04, 0.6), loud, pitch);
            t += between(r, (0.05, 0.32));
        }
        t += between(r, (2.0, 7.0));
    }
    s
}

/// Ice giving: a crack that runs away, small ones after it.
fn ice_cracks(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice(
        "crack",
        ice(Air {
            dull_hz: 3_200.0,
            room: 0.9,
            wet: 0.4,
        }),
    );
    let mut t = 0.1;
    s.at("crack", When(t, 0.5, 3.0), 0.9, between(r, (0.6, 0.9)));
    for _ in 0..whole(r, 1, 4) {
        t += between(r, (0.4, 4.0));
        let pitch = libm::roundf(between(r, (1.0, 1.9)) * 20.0) / 20.0;
        s.at("crack", When(t, 0.5, 2.4), between(r, (0.15, 0.45)), pitch);
    }
    s
}

/// The ground, or something falling, a long way off.
fn rumbles(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    let air = Air {
        dull_hz: 700.0,
        room: 0.9,
        wet: 0.3,
    };
    s.voice("a", rumble(grain_of(r), air));
    s.voice("b", rumble(grain_of(r), air));
    s.at("a", When(0.1, between(r, (1.2, 2.6)), 5.0), 0.95, 1.0);
    if whole(r, 0, 1) > 0 {
        s.at("b", When(between(r, (3.0, 6.0)), 1.0, 5.0), 0.55, 1.0);
    }
    s
}

/// Steam: a puff, and a longer one.
fn steam_puffs(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice("puff", steam(grain_of(r)));
    let mut t = 0.1;
    for _ in 0..whole(r, 2, 4) {
        let held = libm::roundf(between(r, (0.8, 3.2)) * 5.0) / 5.0;
        s.at("puff", When(t, held, 2.2), between(r, (0.35, 0.9)), 1.0);
        t += held + between(r, (0.8, 4.0));
    }
    s
}

/// Drops into a little water.
fn drips(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice(
        "drop",
        drop(Air {
            dull_hz: 9_000.0,
            room: 0.5,
            wet: 0.18,
        }),
    );
    let mut t = 0.05;
    for _ in 0..whole(r, 6, 12) {
        let pitch = libm::roundf(between(r, (0.7, 1.3)) * 25.0) / 25.0;
        s.at("drop", When(t, 0.1, 0.8), between(r, (0.35, 1.0)), pitch);
        t += *pick(r, &[0.19, 0.5, 1.2, 1.9]) * between(r, (0.8, 1.3));
    }
    s
}

/// Marmots: one sharp whistle, a second, and quiet.
fn marmots(r: &mut ChaCha8Rng) -> Score {
    let mut s = Score::seconds();
    s.voice(
        "whistle",
        whistle(
            0.08,
            0.12,
            None,
            Air {
                dull_hz: 3_400.0,
                room: 0.85,
                wet: 0.34,
            },
        ),
    );
    let base = between(r, (1.05, 1.25));
    let mut t = 0.1;
    for _ in 0..whole(r, 1, 3) {
        s.at("whistle", When(t, 0.16, 1.8), between(r, (0.6, 1.0)), base);
        t += between(r, (0.8, 4.0));
    }
    s
}
