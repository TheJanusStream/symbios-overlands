//! The voices of animals and people: the sound of each call as samples, made
//! by a small throat from numbers that were read off recordings of real
//! calls. Nothing here decides anything in a world; the same arguments give
//! the same samples on one machine.

mod beasts;
mod birds;
mod cast;
mod people;
mod score;
mod small;
mod throat;

use throat::Dice;

/// Samples a second; one channel.
pub const RATE: u32 = 24_000;

/// People: how many voices there are, from the deepest to the highest, and how
/// many murmured sentences. The first four of these are questions and short
/// answers, the others take two to four seconds.
pub const SPEAKERS: u8 = 8;
pub const LINES: u8 = 12;

/// Why somebody says something.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Say {
    /// What one hears of them when nothing is the matter: a moo, a miaow, a
    /// murmured sentence.
    Idle,
    /// Somebody came too near, or they take off: a bark of alarm, a honk, a
    /// rattle.
    Alarm,
    /// Glad to see one: a dog's bark, a person's short hello.
    Hello,
    /// Stroked or fed: a purr, a soft nicker, contented clucks.
    Pleased,
}

/// When somebody says something of themselves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    Day,
    Night,
    Always,
}

/// One murmured sentence of a voice.
pub fn murmur(speaker: u8, line: u8) -> Option<Vec<f32>> {
    people::murmur(speaker, line)
}

/// A voice's short greeting.
pub fn hello(speaker: u8) -> Option<Vec<f32>> {
    people::hello(speaker)
}

/// How a kind says it, and how the game is to let it be heard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Manner {
    /// How far off it is as loud as close by (m).
    pub reach: f32,
    /// How loud close by, 0..1, against the loudest of them all.
    pub loud: f32,
    /// Seconds from one call to the next of one animal alone, on average.
    /// Nought: never of itself.
    pub every: f32,
    /// How readily another of the herd answers, 0..1.
    pub answers: f32,
    pub when: When,
    /// How many takes there are.
    pub takes: u8,
}

/// The name people go by here; the animals go by the engine's.
const PEOPLE: &str = "people";

/// Nothing for who is silent (most insects, spiders, salamanders, a giraffe)
/// and for who is unknown.
pub fn manner(who: &str, say: Say) -> Option<Manner> {
    if who != PEOPLE {
        return cast::manner(who, say);
    }
    let (reach, loud, takes) = match say {
        Say::Idle => (3.5, 0.34, SPEAKERS * LINES),
        Say::Alarm => (5.0, 0.45, SPEAKERS),
        Say::Hello => (4.0, 0.38, SPEAKERS),
        Say::Pleased => (2.5, 0.25, SPEAKERS),
    };
    Some(Manner {
        reach,
        loud,
        every: 0.0,
        answers: if say == Say::Idle { 0.9 } else { 0.3 },
        when: When::Day,
        takes,
    })
}

/// The call, its loudest sample at about 0.9. Never panics, never longer
/// than 8 s, the same samples for the same arguments. A take past the last
/// is one of the others again.
pub fn call(who: &str, say: Say, take: u8) -> Option<Vec<f32>> {
    let take = take % manner(who, say)?.takes.max(1);
    if who == PEOPLE {
        return match say {
            Say::Idle => people::murmur(take % SPEAKERS, take / SPEAKERS),
            Say::Alarm => people::startled(take),
            Say::Hello => people::hello(take),
            Say::Pleased => people::pleased(take),
        };
    }
    let (call, size) = cast::part(who, say)?;
    // The name and the reason seed the chance, so that two kinds with one
    // call do not draw the same takes.
    let seed = who.bytes().fold(say as u32 + 11, |seed, letter| {
        seed.wrapping_mul(31).wrapping_add(u32::from(letter))
    });
    let mut dice = Dice::new(seed.wrapping_mul(64).wrapping_add(u32::from(take)));
    Some(score::perform(call, size, &mut dice))
}

#[cfg(test)]
mod tests;
