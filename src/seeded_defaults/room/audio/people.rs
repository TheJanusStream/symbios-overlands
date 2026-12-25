//! What people do and play in a seeded settlement: a few sounds of work and,
//! in many of them, one player with a tune. Each sounds from the building it
//! belongs to, or a bench before it (`room::heard` picks the one that stands).
//!
//! **Now and then.** A player plays for 25 to 45 seconds and is quiet for
//! two to four minutes, so a visitor meets music and does not live under it.
//! Only where somebody could be playing: not in a settlement at war, and not
//! under every theme. Eight of twenty-four have a player so far, which with
//! the wars makes nearly a quarter of all worlds; so each of theirs has one.
//!
//! **A tune of its own.** [`super::tune`] writes it from the seed; here it
//! gets its instrument, its accompaniment and its hand: strong beats a
//! little louder, a phrase that swells to its middle, nothing quite on the
//! beat.

use bevy_symbios_audio::SequenceRecipe;
use rand_chacha::ChaCha8Rng;

use super::instruments::*;
use super::kit::{Air, NEAR, Score, When, between, hz, pick, semitones, stream, whole};
use super::nature::{HOLLOW_WOOD, creak, struck};
use super::tune::{CALL, CALYPSO, GARDEN, JIG, NIGHT, PAVANE, RAG, Tune, WALTZ, compose};
use crate::seeded_defaults::room::hour::Mood;
use crate::seeded_defaults::scene::{EscalationTier, SceneCharacter, ThemeArchetype};

/// How long a player rests between two tunes, the least and the most (s).
pub const MUSIC_REST: (f32, f32) = (120.0, 240.0);

/// What the names of these sounds' instruments begin with: how "New sound
/// for this world" knows a sound a seed gave a building from one its owner
/// made for it.
const SEEDED: &str = "seeded ";

/// One of a settlement's sounds.
pub struct Played {
    /// What it is, in plain words.
    pub name: &'static str,
    /// The buildings it may sound from, by their catalogue slugs, the
    /// fittest first; none for any of them. A player sits before any other
    /// where none of these stands.
    pub homes: &'static [&'static str],
    /// How far off it is heard at its full strength (m).
    pub reach: f32,
    /// How long it is quiet between two passes, the least and the most (s).
    pub rest: (f32, f32),
    pub recipe: SequenceRecipe,
    /// Whether it is the settlement's player, who sits before a building, not
    /// in it.
    pub music: bool,
}

/// Whether `audio` is a sound a seed gave a building.
pub fn is_seeded(audio: &crate::pds::SovereignAudioConfig) -> bool {
    match audio {
        crate::pds::SovereignAudioConfig::Sequence { recipe } => {
            !recipe.instruments.is_empty()
                && recipe
                    .instruments
                    .iter()
                    .all(|instrument| instrument.id.starts_with(SEEDED))
        }
        _ => false,
    }
}

/// The sounds of the settlement of `scene` in the world of `seed` standing
/// in `mood`, its player first: two sounds of work at the most, and the
/// player where there is one.
pub fn of(scene: &SceneCharacter, seed: u64, mood: Mood) -> Vec<Played> {
    let mut rng = stream(seed, "people");
    if scene.escalation_tier() == EscalationTier::Conflict {
        return Vec::new();
    }
    let mut all = Vec::new();
    if let Some(player) = Player::of(scene.theme) {
        all.push(player.write(seed));
    }
    let mut works = works_of(scene.theme, mood.is_dark()).to_vec();
    for _ in 0..2.min(works.len()) {
        let work = works.remove(whole(&mut rng, 0, works.len() as i32 - 1) as usize);
        all.push(work.write(seed));
    }
    all
}

/// Eight tunes in a row of `theme`'s player, one a seed: to judge the
/// composer by, and not one lucky draw. `None` for a theme with no player.
pub fn album(theme: ThemeArchetype, seeds: &[u64]) -> Option<Vec<SequenceRecipe>> {
    let player = Player::of(theme)?;
    Some(
        seeds
            .iter()
            .map(|&seed| player.write(seed).recipe)
            .collect(),
    )
}

// ---------------------------------------------------------------- players

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Player {
    Fiddler,
    Temple,
    DanceHall,
    Saloon,
    Lutenist,
    Squeezebox,
    Koto,
    SteelPan,
}

impl Player {
    fn of(theme: ThemeArchetype) -> Option<Self> {
        Some(match theme {
            ThemeArchetype::Nordic => Self::Fiddler,
            ThemeArchetype::Mesoamerican => Self::Temple,
            ThemeArchetype::Cyberpunk => Self::DanceHall,
            ThemeArchetype::WildWest => Self::Saloon,
            ThemeArchetype::Medieval => Self::Lutenist,
            ThemeArchetype::Pirate => Self::Squeezebox,
            ThemeArchetype::FeudalJapan => Self::Koto,
            ThemeArchetype::CoastalResort => Self::SteelPan,
            _ => return None,
        })
    }

    fn write(self, seed: u64) -> Played {
        let rng = &mut stream(seed, "player");
        // The name, where it plays, how far one hears it, how much louder
        // than its instruments are written, and the piece.
        let (name, homes, reach, louder, score): (_, &[&str], _, _, _) = match self {
            Self::Fiddler => (
                "fiddler",
                &["mead_hall", "turf_house", "boathouse", "sod_shelter"],
                32.0,
                0.0,
                fiddler(seed, rng),
            ),
            Self::Temple => (
                "temple_music",
                &["step_pyramid", "causeway_temple", "shrine", "palace_range"],
                32.0,
                1.0,
                temple(seed, rng),
            ),
            Self::DanceHall => (
                "dance_hall",
                &[
                    "arcade_block",
                    "neon_megatower",
                    "container_stack",
                    "scrap_shanty",
                ],
                20.0,
                -1.0,
                dance_hall(seed, rng),
            ),
            Self::Saloon => (
                "saloon_piano",
                &["saloon", "general_store", "prospector_shack"],
                20.0,
                0.0,
                saloon(seed, rng),
            ),
            Self::Lutenist => (
                "lute",
                &[
                    "market_hall",
                    "medieval_castle",
                    "lake_castle",
                    "wattle_hovel",
                    "well_house",
                ],
                24.0,
                0.5,
                lutenist(seed, rng),
            ),
            Self::Squeezebox => (
                "squeezebox",
                &[
                    "harbour_tavern",
                    "prize_warehouse",
                    "careening_slip",
                    "rotting_hulk",
                ],
                28.0,
                7.5,
                sailor(seed, rng),
            ),
            Self::Koto => (
                "koto",
                &["tea_house", "lakeside_shrine", "pagoda", "minka", "dojo"],
                24.0,
                0.0,
                garden(seed, rng),
            ),
            Self::SteelPan => (
                "steel_pan",
                &[
                    "boardwalk_shops",
                    "resort_pier",
                    "beach_house",
                    "grand_hotel",
                    "bait_stand",
                ],
                28.0,
                1.0,
                beach(seed, rng),
            ),
        };
        played(name, homes, reach, MUSIC_REST, louder, score, true)
    }
}

fn played(
    name: &'static str,
    homes: &'static [&'static str],
    reach: f32,
    rest: (f32, f32),
    louder: f32,
    mut score: Score,
    music: bool,
) -> Played {
    score.louder(louder);
    let mut recipe = score.once();
    for instrument in &mut recipe.instruments {
        instrument.id.insert_str(0, SEEDED);
    }
    for event in recipe.tracks.iter_mut().flat_map(|track| &mut track.events) {
        event.instrument_id.insert_str(0, SEEDED);
    }
    Played {
        name,
        homes,
        reach,
        rest,
        recipe,
        music,
    }
}

/// The ratio that brings an instrument written at `from` to the MIDI note
/// `note`.
fn to(note: i32, from: i32) -> f32 {
    semitones((note - from) as f32)
}

/// A note of a tune as a hand plays it: its onset, how long it is and how
/// loud, in beats of two eighths. A little early or late, louder on the
/// strong beat, the phrase swelling to its middle.
fn by_hand(tune: &Tune, index: usize, rng: &mut ChaCha8Rng) -> (f32, f32, f32) {
    let note = tune.notes[index];
    let phrase = 4 * tune.bar;
    let along = (note.at % phrase) as f32 / phrase as f32;
    let swell = 0.78 + 0.22 * libm::sinf(std::f32::consts::PI * along);
    let beat = if note.at.is_multiple_of(tune.bar) {
        1.0
    } else if note.at.is_multiple_of(2) {
        0.9
    } else {
        0.8
    };
    (
        note.at as f32 / 2.0 + between(rng, (0.008, 0.034)),
        note.len as f32 / 2.0,
        swell * beat,
    )
}

/// A home note for the tune, so that two worlds of one theme are not in one
/// key.
fn key(rng: &mut ChaCha8Rng, around: i32) -> i32 {
    around + whole(rng, -2, 2)
}

/// The fiddler: the tune, an open string under each bar, and a turn before
/// some strong notes.
fn fiddler(seed: u64, rng: &mut ChaCha8Rng) -> Score {
    let air = Air {
        dull_hz: 3_400.0,
        room: 0.7,
        wet: 0.22,
    };
    let tune = compose(&WALTZ, seed);
    let home = key(rng, 62);
    let mut s = Score::new(between(rng, (98.0, 112.0)));
    s.voice("fiddle", fiddle(air));
    let last = tune.notes.len() - 1;
    for (k, note) in tune.notes.iter().enumerate() {
        let (mut at, mut len, loud) = by_hand(&tune, k, rng);
        let strong = note.at.is_multiple_of(tune.bar);
        if strong && k > 0 && len >= 1.0 && whole(rng, 0, 9) < 4 {
            let above = home + WALTZ.semitones(note.step + 1);
            s.at("fiddle", When(at, 0.09, 0.1), loud * 0.4, to(above, FIDDLE));
            at += 0.09;
            len -= 0.09;
        }
        let (gate, ring) = if k == last {
            (len + 1.2, 2.4)
        } else {
            (len * 0.985, 0.9)
        };
        let pitch = to(home + WALTZ.semitones(note.step), FIDDLE);
        s.at("fiddle", When(at, gate, ring), loud * 0.62, pitch);
    }
    let bar = tune.bar as f32 / 2.0;
    for (b, &chord) in tune.chords.iter().enumerate() {
        let note = home + WALTZ.semitones(chord);
        let note = if note > home + 3 { note - 12 } else { note };
        s.at(
            "fiddle",
            When(b as f32 * bar, bar * 0.96, 0.9),
            0.17,
            to(note, FIDDLE),
        );
    }
    s
}

/// The temple: a shell calls, drums begin, a flute asks, and a choir answers
/// with it.
fn temple(seed: u64, rng: &mut ChaCha8Rng) -> Score {
    let hall = Air {
        dull_hz: 3_600.0,
        room: 0.93,
        wet: 0.42,
    };
    let tune = compose(&CALL, seed);
    let home = key(rng, 69);
    let mut s = Score::new(between(rng, (100.0, 112.0)));
    s.voice("shell", conch(hall));
    s.voice("flute", flute(hall));
    s.voice("choir", choir(hall));
    s.voice("skin drum", drum(74.0, 0.75, 0.25, hall));
    s.voice(
        "log drum",
        struck(262.0, HOLLOW_WOOD, Some((0.3, 900.0)), hall),
    );
    s.at("shell", When(0.1, 2.8, 4.0), 0.8, to(home - 5, CONCH));
    let begin = 4.0;
    let bar = tune.bar as f32 / 2.0;
    for (k, note) in tune.notes.iter().enumerate() {
        let (at, len, loud) = by_hand(&tune, k, rng);
        let pitch = home + CALL.semitones(note.step);
        let answers = (note.at / tune.bar / 4) % 2 == 1;
        let flute = if answers { 0.35 } else { 0.6 };
        s.at(
            "flute",
            When(begin + at, len * 0.95, 4.0),
            loud * flute,
            to(pitch, FLUTE),
        );
        if answers {
            let when = When(begin + (at - 0.05).max(0.0), len, 4.0);
            s.at("choir", when, loud * 0.62, to(pitch - 12, CHOIR));
            s.at("choir", when, loud * 0.36, to(pitch - 19, CHOIR));
        }
    }
    for b in 0..tune.chords.len() {
        let at = begin + b as f32 * bar;
        let full = b >= 4;
        for (beat, loud) in [(0.0, 0.9), (1.5, 0.35), (2.0, 0.65), (3.5, 0.3)] {
            if full || beat == 0.0 || beat == 2.0 {
                let loud = loud * if full { 0.8 } else { 0.5 };
                s.at("skin drum", When(at + beat, 0.3, 3.0), loud, 1.0);
            }
        }
        if b < 2 {
            continue;
        }
        // The log drum's two tongues: a rhythm of its own, one bar in four
        // turned round.
        let line: &[(f32, bool)] = if b % 4 == 3 {
            &[
                (0.0, true),
                (0.5, false),
                (1.0, true),
                (2.0, false),
                (2.5, false),
                (3.0, true),
            ]
        } else {
            &[
                (0.0, true),
                (1.0, false),
                (1.5, false),
                (2.5, true),
                (3.0, false),
            ]
        };
        for &(beat, high) in line {
            let at = at + beat + between(rng, (0.0, 0.012));
            let pitch = if high { 1.25 } else { 1.0 };
            s.at(
                "log drum",
                When(at, 0.2, 2.5),
                between(rng, (0.16, 0.24)),
                pitch,
            );
        }
    }
    // They end together, on the drum.
    let end = begin + tune.chords.len() as f32 * bar;
    s.at("skin drum", When(end, 0.3, 4.0), 0.9, 1.0);
    s.at(
        "choir",
        When(end - 0.03, 1.5, 4.5),
        0.5,
        to(home - 12, CHOIR),
    );
    s
}

/// What a dance hall's wall lets through with its door shut, and open (Hz).
const DOOR: (f32, f32) = (330.0, 3_200.0);

/// The dance hall behind its wall: a pulse one feels, and for some bars, with
/// the door open, a tune.
fn dance_hall(seed: u64, rng: &mut ChaCha8Rng) -> Score {
    let tune = compose(&NIGHT, seed);
    let home = key(rng, 69);
    let mut s = Score::new(between(rng, (114.0, 122.0)));
    let opens = whole(rng, 4, 7) as usize;
    let open = opens..opens + 6;
    for (tag, cutoff) in [("", DOOR.0), (", door open", DOOR.1)] {
        s.voice(&format!("kick{tag}"), club_kick(cutoff));
        s.voice(&format!("clap{tag}"), club_clap(cutoff));
        s.voice(&format!("bass{tag}"), club_bass(cutoff));
        s.voice(&format!("minor chord{tag}"), club_chord(cutoff, 3));
        s.voice(&format!("major chord{tag}"), club_chord(cutoff, 4));
        s.voice(&format!("lead{tag}"), club_lead(cutoff));
    }
    s.voice("hat, door open", club_hat(DOOR.1));
    for (b, &chord) in tune.chords.iter().enumerate() {
        let is_open = open.contains(&b);
        let tag = if is_open { ", door open" } else { "" };
        let near = if is_open { 1.0 } else { 0.5 };
        let at = b as f32 * 4.0;
        let root = NIGHT.semitones(chord);
        let low = if root > 5 { root - 12 } else { root };
        for beat in 0..4 {
            let x = at + beat as f32;
            s.at(&format!("kick{tag}"), When(x, 0.2, 0.5), 0.85 * near, 1.0);
            if beat % 2 == 1 {
                s.at(&format!("clap{tag}"), When(x, 0.2, 0.3), 0.4 * near, 1.0);
            }
            if is_open {
                s.at("hat, door open", When(x + 0.5, 0.1, 0.1), 0.5, 1.0);
            }
            let note = home - 36 + low + if beat == 3 { 7 } else { 0 };
            let when = When(x + 0.5, 0.42, 0.15);
            s.at(
                &format!("bass{tag}"),
                when,
                0.62 * near,
                to(note, CLUB_BASS),
            );
        }
        let third = NIGHT.semitones(chord + 2) - root;
        let chord = if third == 3 {
            "minor chord"
        } else {
            "major chord"
        };
        for (beat, len) in [(0.0, 0.9), (1.5, 1.45)] {
            let when = When(at + beat, len, 0.5);
            let pitch = to(home - 12 + root, CLUB_SYNTH);
            s.at(&format!("{chord}{tag}"), when, 0.4 * near, pitch);
        }
    }
    for (k, note) in tune.notes.iter().enumerate() {
        let (_, len, loud) = by_hand(&tune, k, rng);
        let is_open = open.contains(&((note.at / tune.bar) as usize));
        let (id, loud) = if is_open {
            ("lead, door open", loud * 0.5)
        } else {
            ("lead", loud * 0.18)
        };
        let when = When(note.at as f32 / 2.0, len * 0.85, 0.3);
        s.at(
            id,
            when,
            loud,
            to(home + NIGHT.semitones(note.step), CLUB_SYNTH),
        );
    }
    s
}

/// The saloon's piano: the tune over a left hand that strides.
fn saloon(seed: u64, rng: &mut ChaCha8Rng) -> Score {
    let door = Air {
        dull_hz: 3_000.0,
        room: 0.45,
        wet: 0.16,
    };
    let tune = compose(&RAG, seed);
    let home = key(rng, 60);
    let mut s = Score::new(between(rng, (100.0, 112.0)));
    s.voice("piano", piano(door));
    // Swing: the second eighth of a beat comes late.
    let swung = |at: u32| (at / 2) as f32 + if at % 2 == 1 { 0.58 } else { 0.0 };
    let held = |len: f32| libm::ceilf(len * 0.9 * 4.0) / 4.0;
    for (k, note) in tune.notes.iter().enumerate() {
        let (_, len, loud) = by_hand(&tune, k, rng);
        let at = swung(note.at) + between(rng, (0.0, 0.014));
        let pitch = home + 12 + RAG.semitones(note.step);
        s.at(
            "piano",
            When(at, held(len), 0.5),
            loud * 0.6,
            to(pitch, PIANO),
        );
        // The strong notes get their third below; the last phrase is played
        // in octaves.
        if note.at.is_multiple_of(tune.bar) || note.len >= 3 {
            let under = home + 12 + RAG.semitones(note.step - 2);
            let when = When(at + 0.006, held(len), 0.5);
            s.at("piano", when, loud * 0.34, to(under, PIANO));
        }
        if note.at / tune.bar >= 12 {
            s.at(
                "piano",
                When(at, held(len), 0.5),
                loud * 0.3,
                to(pitch - 12, PIANO),
            );
        }
    }
    let last = tune.chords.len() - 1;
    for (b, &chord) in tune.chords.iter().enumerate() {
        let at = b as f32 * 4.0;
        let low = |step: i32| {
            let note = home - 24 + RAG.semitones(chord + step);
            if note < 33 { note + 12 } else { note }
        };
        s.at("piano", When(at, 0.75, 0.5), 0.5, to(low(0), PIANO));
        if b != last {
            let fifth = low(4) - if low(4) > 45 { 12 } else { 0 };
            s.at("piano", When(at + 2.0, 0.75, 0.5), 0.42, to(fifth, PIANO));
        }
        for beat in if b == last { [1.0, 2.0] } else { [1.0, 3.0] } {
            // Third and fifth: the root is in the bass, and a note less is a
            // note less in the record.
            for step in [2, 4] {
                let when = When(at + beat + between(rng, (0.0, 0.01)), 0.25, 0.5);
                let note = home - 12 + RAG.semitones(chord + step);
                s.at("piano", when, 0.26, to(note, PIANO));
            }
        }
    }
    s
}

/// The lutenist: the tune, a bass string on every bar and a broken fifth
/// under the long notes.
fn lutenist(seed: u64, rng: &mut ChaCha8Rng) -> Score {
    let court = Air {
        dull_hz: 5_200.0,
        room: 0.6,
        wet: 0.2,
    };
    let tune = compose(&PAVANE, seed);
    let home = key(rng, 62);
    let mut s = Score::new(between(rng, (96.0, 110.0)));
    s.voice("lute", lute(court));
    for (k, note) in tune.notes.iter().enumerate() {
        let (at, len, loud) = by_hand(&tune, k, rng);
        let pitch = home + PAVANE.semitones(note.step);
        s.at("lute", When(at, len, 1.4), loud * 0.8, to(pitch, LUTE));
    }
    let bar = tune.bar as f32 / 2.0;
    for (b, &chord) in tune.chords.iter().enumerate() {
        let at = b as f32 * bar;
        let root = home - 12 + PAVANE.semitones(chord);
        let root = if root > home - 5 { root - 12 } else { root };
        s.at("lute", When(at, bar * 0.9, 1.4), 0.62, to(root, LUTE));
        for (beat, step, loud) in [(1.0, 7, 0.3), (2.0, 12, 0.36), (3.0, 7, 0.28)] {
            let when = When(at + beat + between(rng, (0.0, 0.02)), 0.9, 1.4);
            s.at("lute", when, loud, to(root + step, LUTE));
        }
    }
    // The last note over its own bass, once more, spread.
    let end = tune.chords.len() as f32 * bar;
    for (k, step) in [-12, -5, 0].into_iter().enumerate() {
        s.at(
            "lute",
            When(end + 0.07 * k as f32, 1.5, 2.0),
            0.6,
            to(home + step, LUTE),
        );
    }
    s
}

/// The sailor: the jig twice over two droning notes, a foot on the boards.
fn sailor(seed: u64, rng: &mut ChaCha8Rng) -> Score {
    let quay = Air {
        dull_hz: 3_600.0,
        room: 0.5,
        wet: 0.16,
    };
    let tune = compose(&JIG, seed);
    let home = key(rng, 67);
    let mut s = Score::new(between(rng, (152.0, 170.0)));
    s.voice("squeezebox", squeezebox(quay));
    s.voice("foot", drum(88.0, 0.12, 0.5, quay));
    let bar = tune.bar as f32 / 2.0;
    let whole_tune = tune.chords.len() as f32 * bar;
    for time in 0..2 {
        let begin = time as f32 * whole_tune;
        for (k, note) in tune.notes.iter().enumerate() {
            let (at, len, loud) = by_hand(&tune, k, rng);
            let pitch = home + JIG.semitones(note.step);
            let last = time == 1 && k + 1 == tune.notes.len();
            let gate = if last { len + 1.5 } else { len * 0.86 };
            s.at(
                "squeezebox",
                When(begin + at, gate, 0.6),
                loud * 0.6,
                to(pitch, SQUEEZEBOX),
            );
        }
        for (b, &chord) in tune.chords.iter().enumerate() {
            let at = begin + b as f32 * bar;
            let root = home - 12 + JIG.semitones(chord);
            let root = if root > home - 3 { root - 12 } else { root };
            s.at(
                "squeezebox",
                When(at, bar * 0.55, 0.5),
                0.26,
                to(root, SQUEEZEBOX),
            );
            s.at(
                "squeezebox",
                When(at, bar * 0.55, 0.5),
                0.2,
                to(root + 7, SQUEEZEBOX),
            );
            if time == 1 {
                s.at("foot", When(at, 0.1, 0.4), 0.55, 1.0);
                s.at("foot", When(at + bar / 2.0, 0.1, 0.4), 0.3, 1.0);
            }
        }
    }
    s
}

/// The koto: the tune with much room round it, its octave under the strong
/// notes, and now and then a run down the strings.
fn garden(seed: u64, rng: &mut ChaCha8Rng) -> Score {
    let garden = Air {
        dull_hz: 6_000.0,
        room: 0.7,
        wet: 0.24,
    };
    let tune = compose(&GARDEN, seed);
    let home = key(rng, 62);
    let mut s = Score::new(between(rng, (88.0, 100.0)));
    s.voice("koto", koto(garden));
    let bar = tune.bar as f32 / 2.0;
    for (k, note) in tune.notes.iter().enumerate() {
        let (at, len, loud) = by_hand(&tune, k, rng);
        let pitch = home + GARDEN.semitones(note.step);
        s.at("koto", When(at, len, 2.4), loud * 0.75, to(pitch, KOTO));
        if note.at.is_multiple_of(tune.bar) {
            s.at(
                "koto",
                When(at + 0.02, len, 2.4),
                loud * 0.4,
                to(pitch - 12, KOTO),
            );
        }
        // A held note is struck again, softer: how a plucked string sings.
        if note.len >= 6 {
            for (after, soft) in [(1.5, 0.3), (2.0, 0.22)] {
                s.at(
                    "koto",
                    When(at + after, 0.5, 2.4),
                    loud * soft,
                    to(pitch, KOTO),
                );
            }
        }
    }
    for (b, &chord) in tune.chords.iter().enumerate() {
        if b % 2 == 0 {
            let root = home - 24 + GARDEN.semitones(chord);
            let root = if root < 41 { root + 12 } else { root };
            s.at(
                "koto",
                When(b as f32 * bar + 0.03, 2.0, 2.4),
                0.45,
                to(root, KOTO),
            );
        }
    }
    // Down the strings, from the top to home, slowing.
    let mut at = tune.chords.len() as f32 * bar;
    for step in (0..=5).rev() {
        let pitch = home + GARDEN.semitones(step);
        s.at(
            "koto",
            When(at, 0.6, 3.0),
            0.3 + 0.05 * step as f32,
            to(pitch, KOTO),
        );
        at += 0.17 + 0.05 * (5 - step) as f32;
    }
    s
}

/// The steel pan: the tune, a low pan on the off beats and a shaker.
fn beach(seed: u64, rng: &mut ChaCha8Rng) -> Score {
    let beach = Air {
        dull_hz: 5_200.0,
        room: 0.5,
        wet: 0.16,
    };
    let tune = compose(&CALYPSO, seed);
    let home = key(rng, 65);
    let mut s = Score::new(between(rng, (108.0, 120.0)));
    s.voice("steel pan", pan(beach));
    s.voice("shaker", scrape(28, 5_200.0, beach));
    let bar = tune.bar as f32 / 2.0;
    for (k, note) in tune.notes.iter().enumerate() {
        let (at, len, loud) = by_hand(&tune, k, rng);
        let pitch = home + CALYPSO.semitones(note.step);
        s.at("steel pan", When(at, len, 0.8), loud * 0.8, to(pitch, PAN));
        // A long note is rolled, as a pan's are.
        if note.len >= 5 {
            for roll in 1..5 {
                let when = When(at + 0.25 * roll as f32, 0.2, 0.8);
                s.at("steel pan", when, loud * 0.35, to(pitch, PAN));
            }
        }
    }
    for (b, &chord) in tune.chords.iter().enumerate() {
        let at = b as f32 * bar;
        let root = home - 12 + CALYPSO.semitones(chord);
        let root = if root > home - 3 { root - 12 } else { root };
        for (beat, step, loud) in [(0.0, 0, 0.6), (1.5, 7, 0.36), (3.0, 4, 0.34)] {
            // The chord's own third: major on some steps, minor on others.
            let step = if step == 4 {
                CALYPSO.semitones(chord + 2) - CALYPSO.semitones(chord)
            } else {
                step
            };
            s.at(
                "steel pan",
                When(at + beat, 0.4, 0.8),
                loud,
                to(root + step, PAN),
            );
        }
        for beat in 0..4 {
            let loud = if beat % 2 == 1 { 0.3 } else { 0.16 };
            s.at("shaker", When(at + beat as f32 + 0.5, 0.06, 0.2), loud, 1.0);
        }
    }
    s
}

// ------------------------------------------------------------------- work

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Work {
    ChurchBell,
    ChapelBell,
    Axe,
    SheepBells,
    Grinding,
    Chipping,
    Lamp,
    Train,
    Announcement,
    Sign,
    WindPump,
    Horse,
    SaloonTalk,
    Smith,
    MarketTalk,
    Winch,
    Rigging,
    ShipsBell,
    TavernTalk,
    Mallet,
    WaterBamboo,
    TempleBell,
    WindChime,
    Broom,
    TerraceTalk,
    Halyards,
}

/// A theme's sounds of work: by day, or after dark, when the tools lie down.
fn works_of(theme: ThemeArchetype, dark: bool) -> &'static [Work] {
    use Work::*;
    match (theme, dark) {
        (ThemeArchetype::Nordic, false) => &[ChurchBell, Axe, SheepBells],
        (ThemeArchetype::Nordic, true) => &[ChurchBell, SheepBells],
        (ThemeArchetype::Mesoamerican, false) => &[Grinding, Chipping],
        (ThemeArchetype::Mesoamerican, true) => &[],
        (ThemeArchetype::Cyberpunk, _) => &[Lamp, Train, Announcement],
        (ThemeArchetype::WildWest, false) => &[Sign, WindPump, Horse],
        (ThemeArchetype::WildWest, true) => &[Sign, WindPump, Horse, SaloonTalk],
        (ThemeArchetype::Medieval, false) => &[ChapelBell, Smith, MarketTalk, Winch],
        (ThemeArchetype::Medieval, true) => &[ChapelBell, Winch],
        (ThemeArchetype::Pirate, false) => &[Rigging, ShipsBell, Mallet],
        (ThemeArchetype::Pirate, true) => &[Rigging, ShipsBell, TavernTalk],
        (ThemeArchetype::FeudalJapan, false) => &[WaterBamboo, WindChime, Broom, TempleBell],
        (ThemeArchetype::FeudalJapan, true) => &[WaterBamboo, WindChime, TempleBell],
        (ThemeArchetype::CoastalResort, _) => &[TerraceTalk, Halyards],
        _ => &[],
    }
}

/// Across a village.
const ACROSS: Air = Air {
    dull_hz: 3_200.0,
    room: 0.6,
    wet: 0.2,
};

impl Work {
    fn write(self, seed: u64) -> Played {
        let (name, homes, reach, rest, louder): (_, &[&str], _, _, _) = match self {
            Self::ChurchBell => ("church_bell", &["stave_church"], 40.0, (100.0, 240.0), -2.5),
            Self::ChapelBell => (
                "chapel_bell",
                &["chapel", "medieval_castle"],
                40.0,
                (100.0, 240.0),
                -2.0,
            ),
            Self::Axe => ("axe", &[], 32.0, (14.0, 45.0), 7.0),
            Self::SheepBells => ("sheep_bells", &[], 20.0, (6.0, 22.0), 1.5),
            Self::Grinding => (
                "grinding_maize",
                &["maize_granary", "adobe_hut"],
                13.0,
                (10.0, 35.0),
                5.0,
            ),
            Self::Chipping => (
                "stone_cutter",
                &["stela", "ball_court"],
                24.0,
                (12.0, 40.0),
                6.0,
            ),
            Self::Lamp => ("buzzing_lamp", &[], 7.0, (4.0, 20.0), -3.5),
            Self::Train => (
                "train",
                &["parking_stack", "neon_dock"],
                50.0,
                (70.0, 200.0),
                3.0,
            ),
            Self::Announcement => ("announcement", &[], 34.0, (90.0, 240.0), 2.5),
            Self::Sign => (
                "swinging_sign",
                &["general_store", "saloon", "jail"],
                11.0,
                (7.0, 28.0),
                8.0,
            ),
            Self::WindPump => ("wind_pump", &["water_tower"], 20.0, (8.0, 30.0), 7.0),
            Self::Horse => (
                "horse",
                &["general_store", "jail", "saloon"],
                13.0,
                (15.0, 60.0),
                4.0,
            ),
            Self::SaloonTalk => ("saloon_talk", &["saloon"], 11.0, (5.0, 20.0), 5.0),
            Self::Smith => ("smith", &["blacksmith"], 30.0, (16.0, 55.0), 4.0),
            Self::MarketTalk => ("market_talk", &["market_hall"], 14.0, (6.0, 25.0), 7.0),
            Self::Winch => ("well_winch", &["well_house"], 15.0, (25.0, 80.0), 8.0),
            Self::Rigging => ("rigging", &[], 16.0, (6.0, 26.0), 9.5),
            Self::ShipsBell => ("ships_bell", &[], 34.0, (90.0, 220.0), 1.0),
            Self::TavernTalk => ("tavern_talk", &["harbour_tavern"], 12.0, (5.0, 20.0), 6.5),
            Self::Mallet => (
                "mallet",
                &["careening_slip", "prize_warehouse"],
                28.0,
                (14.0, 50.0),
                6.5,
            ),
            Self::WaterBamboo => ("water_bamboo", &[], 18.0, (14.0, 32.0), 5.5),
            Self::TempleBell => (
                "temple_bell",
                &["pagoda", "lakeside_shrine"],
                42.0,
                (120.0, 280.0),
                -3.0,
            ),
            Self::WindChime => (
                "wind_chime",
                &["tea_house", "machiya_row"],
                12.0,
                (7.0, 35.0),
                -2.0,
            ),
            Self::Broom => (
                "broom",
                &["dojo", "lakeside_shrine", "minka"],
                13.0,
                (12.0, 45.0),
                0.5,
            ),
            Self::TerraceTalk => (
                "terrace_talk",
                &["grand_hotel", "boardwalk_shops", "beach_house"],
                13.0,
                (6.0, 25.0),
                8.5,
            ),
            Self::Halyards => (
                "halyards",
                &["resort_pier", "bait_stand"],
                16.0,
                (5.0, 24.0),
                -0.5,
            ),
        };
        let score = self.score(&mut stream(seed, name));
        played(name, homes, reach, rest, louder, score, false)
    }

    /// What it sounds like, in seconds.
    fn score(self, r: &mut ChaCha8Rng) -> Score {
        let mut s = Score::seconds();
        match self {
            Self::ChurchBell | Self::ChapelBell => {
                let note = whole(r, 46, 52) + if self == Self::ChapelBell { 7 } else { 0 };
                let air = Air {
                    dull_hz: 3_000.0,
                    room: 0.8,
                    wet: 0.25,
                };
                s.voice(
                    "bell",
                    struck(hz(note as f32), BELL, Some((0.2, 1_400.0)), air),
                );
                let step = between(r, (3.0, 3.6));
                for k in 0..whole(r, 3, 6) {
                    s.at(
                        "bell",
                        When(0.05 + step * k as f32, 0.5, 8.0),
                        between(r, (0.75, 0.95)),
                        1.0,
                    );
                }
            }
            Self::Axe => {
                let f = between(r, (270.0, 350.0));
                s.voice("axe", struck(f, HOLLOW_WOOD, Some((1.3, 1_500.0)), ACROSS));
                blows(&mut s, r, "axe", (3, 6), (1.35, 1.7), 1.4, (0.94, 1.06));
            }
            Self::Smith => {
                let f = between(r, (820.0, 1_050.0));
                s.voice("hammer", struck(f, ANVIL, Some((0.5, 2_400.0)), ACROSS));
                let mut at = 0.05;
                for _ in 0..whole(r, 4, 8) {
                    // One blow, and the hammer left to bounce.
                    s.at("hammer", When(at, 0.2, 1.2), between(r, (0.7, 1.0)), 1.0);
                    s.at("hammer", When(at + 0.24, 0.1, 0.8), 0.25, 1.02);
                    at += between(r, (0.82, 0.95));
                }
            }
            Self::Mallet => {
                let f = between(r, (190.0, 250.0));
                s.voice("mallet", struck(f, HOLLOW_WOOD, Some((0.8, 700.0)), ACROSS));
                blows(
                    &mut s,
                    r,
                    "mallet",
                    (5, 10),
                    (0.55, 0.68),
                    1.0,
                    (0.97, 1.04),
                );
            }
            Self::Chipping => {
                let f = between(r, (1_250.0, 1_700.0));
                s.voice("chisel", struck(f, STONE, Some((0.5, 3_000.0)), ACROSS));
                blows(&mut s, r, "chisel", (6, 14), (0.3, 0.42), 0.8, (0.92, 1.1));
            }
            Self::SheepBells => {
                let air = Air {
                    dull_hz: 2_600.0,
                    room: 0.7,
                    wet: 0.26,
                };
                s.voice("one", struck(1_180.0, SMALL_BELL, None, air));
                s.voice("other", struck(930.0, SMALL_BELL, None, air));
                let mut at = 0.05;
                for _ in 0..whole(r, 3, 5) {
                    for _ in 0..whole(r, 2, 5) {
                        let id = *pick(r, &["one", "other"]);
                        s.at(id, When(at, 0.2, 1.2), between(r, (0.3, 1.0)), 1.0);
                        at += between(r, (0.18, 0.6));
                    }
                    at += between(r, (1.0, 4.0));
                }
            }
            Self::Grinding => {
                s.voice("stone", scrape(whole(r, 1, 9_999) as u32, 900.0, NEAR));
                let mut at = 0.05;
                for k in 0..whole(r, 8, 14) {
                    let pitch = if k % 2 == 0 { 1.0 } else { 0.8 };
                    s.at("stone", When(at, 0.32, 0.4), between(r, (0.6, 0.95)), pitch);
                    at += between(r, (0.62, 0.74));
                }
            }
            Self::Broom => {
                s.voice("broom", scrape(whole(r, 1, 9_999) as u32, 2_600.0, NEAR));
                let mut at = 0.05;
                for _ in 0..whole(r, 5, 10) {
                    s.at("broom", When(at, 0.4, 0.4), between(r, (0.5, 0.9)), 1.0);
                    at += between(r, (1.05, 1.35));
                }
            }
            Self::Lamp => {
                s.voice("tube", neon(whole(r, 1, 9_999) as u32));
                s.at("tube", When(0.05, between(r, (5.0, 11.0)), 0.9), 0.8, 1.0);
            }
            Self::Train => {
                let air = Air {
                    dull_hz: 2_400.0,
                    room: 0.85,
                    wet: 0.3,
                };
                s.voice("train", train(whole(r, 1, 9_999) as u32, 5.0, 6.5, air));
                s.at("train", When(0.05, 6.0, 8.0), 0.9, 1.0);
            }
            Self::Announcement => {
                let far = Air {
                    dull_hz: 1_500.0,
                    room: 0.92,
                    wet: 0.45,
                };
                s.voice("chime", struck(hz(69.0), CHIME, None, far));
                s.voice("voice", talk(whole(r, 1, 9_999) as u32, 1, far));
                let chime: &[i32] = pick::<&[i32]>(r, &[&[0, 5, 8, 3], &[7, 3, 0], &[0, 4, 7, 12]]);
                for (k, &step) in chime.iter().enumerate() {
                    s.at(
                        "chime",
                        When(0.05 + 0.42 * k as f32, 0.3, 2.6),
                        0.7,
                        semitones(step as f32),
                    );
                }
                s.at("voice", When(1.9, between(r, (3.5, 6.0)), 3.0), 0.9, 1.9);
            }
            Self::Sign => {
                let f = between(r, (460.0, 560.0));
                s.voice("out", creak(f, 0.28, 0.35, NEAR));
                s.voice("back", creak(f * 0.9, -0.22, 0.45, NEAR));
                swings(&mut s, r, (2, 5), (0.35, 0.7, 0.45), (1.6, 4.5));
            }
            Self::WindPump => {
                s.voice("out", creak(330.0, 0.35, 0.55, ACROSS));
                s.voice("back", creak(255.0, -0.2, 0.4, ACROSS));
                s.voice(
                    "rod",
                    struck(410.0, SMALL_BELL, Some((0.5, 1_800.0)), ACROSS),
                );
                let mut at = 0.05;
                for _ in 0..whole(r, 4, 7) {
                    s.at("out", When(at, 0.55, 1.0), between(r, (0.4, 0.8)), 1.0);
                    s.at(
                        "back",
                        When(at + 1.25, 0.4, 1.0),
                        between(r, (0.3, 0.6)),
                        1.0,
                    );
                    s.at(
                        "rod",
                        When(at + 1.75, 0.1, 0.9),
                        between(r, (0.2, 0.5)),
                        1.0,
                    );
                    at += between(r, (2.7, 3.6));
                }
            }
            Self::Winch => {
                s.voice("out", creak(290.0, 0.25, 0.5, ACROSS));
                s.voice("back", creak(250.0, -0.15, 0.4, ACROSS));
                swings(&mut s, r, (5, 8), (0.5, 0.62, 0.4), (1.25, 1.4));
            }
            Self::Rigging => {
                s.voice("out", creak(150.0, 0.2, 0.9, ACROSS));
                s.voice("back", creak(128.0, -0.12, 1.1, ACROSS));
                s.voice("block", struck(520.0, HOLLOW_WOOD, None, ACROSS));
                swings(&mut s, r, (2, 4), (0.9, 1.7, 1.1), (3.6, 5.2));
                let mut at = 0.8;
                for _ in 0..whole(r, 2, 6) {
                    s.at(
                        "block",
                        When(at, 0.1, 0.8),
                        between(r, (0.2, 0.6)),
                        between(r, (0.9, 1.15)),
                    );
                    at += between(r, (0.3, 2.6));
                }
            }
            Self::Horse => {
                s.voice("nose", snort(NEAR));
                s.voice("hoof", drum(96.0, 0.1, 0.8, NEAR));
                s.at("nose", When(between(r, (0.05, 1.5)), 0.6, 0.6), 0.8, 1.0);
                let mut at = 2.4;
                for _ in 0..whole(r, 3, 6) {
                    s.at("hoof", When(at, 0.1, 0.3), between(r, (0.4, 0.8)), 1.0);
                    at += *pick(r, &[0.32, 0.6, 1.9]);
                }
            }
            Self::SaloonTalk | Self::MarketTalk | Self::TavernTalk | Self::TerraceTalk => {
                let throats = if self == Self::TerraceTalk { 3 } else { 5 };
                let air = Air {
                    dull_hz: 2_800.0,
                    room: 0.45,
                    wet: 0.16,
                };
                s.voice("talk", talk(whole(r, 1, 9_999) as u32, throats, air));
                let held = between(r, (12.0, 18.0));
                s.at("talk", When(0.05, held, 1.8), 0.85, 1.0);
                if self != Self::MarketTalk {
                    s.voice("glass", struck(2_100.0, GLASS, None, air));
                    let mut at = between(r, (1.5, 4.0));
                    while at < held {
                        let pitch = between(r, (0.85, 1.2));
                        s.at("glass", When(at, 0.1, 0.7), between(r, (0.1, 0.22)), pitch);
                        at += between(r, (3.0, 8.0));
                    }
                }
            }
            Self::ShipsBell => {
                s.voice(
                    "bell",
                    struck(
                        between(r, (860.0, 1_000.0)),
                        SHIP_BELL,
                        Some((0.2, 2_400.0)),
                        ACROSS,
                    ),
                );
                // Struck in pairs, as a watch counts its half hours.
                for pair in 0..whole(r, 1, 4) {
                    let at = 0.05 + 1.5 * pair as f32;
                    s.at("bell", When(at, 0.2, 2.6), 0.85, 1.0);
                    s.at("bell", When(at + 0.42, 0.2, 2.6), 0.75, 1.0);
                }
            }
            Self::WaterBamboo => {
                // A bamboo fills, tips, and knocks once on its stone.
                let air = Air {
                    dull_hz: 5_000.0,
                    room: 0.6,
                    wet: 0.2,
                };
                s.voice("water", super::nature::drop(air));
                s.voice(
                    "bamboo",
                    struck(
                        between(r, (390.0, 470.0)),
                        BAMBOO,
                        Some((0.5, 1_100.0)),
                        air,
                    ),
                );
                let mut at = 0.05;
                for _ in 0..whole(r, 5, 9) {
                    s.at(
                        "water",
                        When(at, 0.1, 0.6),
                        between(r, (0.12, 0.3)),
                        between(r, (0.8, 1.3)),
                    );
                    at += between(r, (0.12, 0.4));
                }
                s.at("bamboo", When(at + 0.35, 0.1, 1.2), 0.95, 1.0);
                s.at("bamboo", When(at + 0.6, 0.1, 1.0), 0.18, 1.04);
            }
            Self::TempleBell => {
                let air = Air {
                    dull_hz: 1_600.0,
                    room: 0.88,
                    wet: 0.3,
                };
                let note = whole(r, 40, 45);
                s.voice(
                    "bell",
                    struck(hz(note as f32), TEMPLE_BELL, Some((0.3, 300.0)), air),
                );
                for k in 0..whole(r, 1, 3) {
                    s.at("bell", When(0.05 + 6.5 * k as f32, 0.5, 9.0), 0.9, 1.0);
                }
            }
            Self::WindChime => {
                s.voice("chime", struck(1_760.0, GLASS, None, NEAR));
                blows(&mut s, r, "chime", (3, 9), (0.12, 0.9), 0.8, (0.8, 1.35));
            }
            Self::Halyards => {
                s.voice(
                    "halyard",
                    struck(1_450.0, SMALL_BELL, Some((0.25, 3_000.0)), ACROSS),
                );
                blows(
                    &mut s,
                    r,
                    "halyard",
                    (6, 16),
                    (0.16, 0.55),
                    0.7,
                    (0.96, 1.05),
                );
            }
        }
        s
    }
}

/// A run of blows with `id`: how many, how far apart, how long each rings,
/// and how far its pitch strays.
fn blows(
    s: &mut Score,
    r: &mut ChaCha8Rng,
    id: &str,
    (least, most): (i32, i32),
    apart: (f32, f32),
    ring: f32,
    pitch: (f32, f32),
) {
    let mut at = 0.05;
    for _ in 0..whole(r, least, most) {
        let pitch = libm::roundf(between(r, pitch) * 50.0) / 50.0;
        s.at(id, When(at, 0.2, ring), between(r, (0.5, 1.0)), pitch);
        at += between(r, apart);
    }
}

/// Something swinging: out and back, `(out, when it turns, back)` seconds.
fn swings(
    s: &mut Score,
    r: &mut ChaCha8Rng,
    (least, most): (i32, i32),
    (out, turn, back): (f32, f32, f32),
    apart: (f32, f32),
) {
    let mut at = 0.05;
    for _ in 0..whole(r, least, most) {
        s.at("out", When(at, out, 0.8), between(r, (0.45, 0.8)), 1.0);
        s.at(
            "back",
            When(at + turn, back, 0.8),
            between(r, (0.35, 0.65)),
            1.0,
        );
        at += between(r, apart);
    }
}
