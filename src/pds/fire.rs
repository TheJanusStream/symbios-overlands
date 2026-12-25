//! How a fire is drawn: the optional `fire` settings of a particle emitter.
//!
//! An emitter that carries a [`FireLook`] is drawn from the flame books
//! (`symbios_texture::fire_book`): flames that stand on their fuel and burn
//! through one picture after another, smoke that rolls and thins, embers that
//! streak. [`world_builder::particles::fire`](crate::world_builder::particles)
//! draws them. The emitter's other settings stay what they always were, and
//! say two things: how a client from before the books draws this fire - it
//! skips the key it does not know - and, for smoke and embers, how fast they
//! rise, how long they last and how big they grow, which both draw by.
//!
//! So a fire is not a kind of its own, and no saved world changes by itself:
//! an emitter without the key is drawn as it was, and writes the bytes it did.
//!
//! Which book is a plain word ([`FireBookName`]), not a tagged union: a word
//! from a newer client is kept as it was read and written back unchanged, and
//! the emitter is drawn the old way until this client knows it.

use serde::{Deserialize, Serialize};

use super::types::{Fp, Fp2, Fp3};

/// Which book an emitter's fire is drawn from.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(from = "String", into = "String")]
pub enum FireBookName {
    /// A candle's or a lamp's: one leaf of flame that sways and hardly
    /// flickers.
    Calm,
    /// Licking tongues that rise, part and come again: a brazier, a campfire,
    /// a torch.
    #[default]
    Tongues,
    /// A wide roaring fire: a bonfire, a beacon, a burning wreck.
    Sheet,
    /// A flame under pressure, along the emitter's own up: a gas flare, a
    /// forge's blast, a thruster.
    Jet,
    /// Puffs of smoke, lit from below by the fire under them.
    Smoke,
    /// Glowing motes, each a streak along its own flight.
    Embers,
    /// A word this client does not know, kept as read.
    Other(String),
}

impl FireBookName {
    /// Every book this client draws, in the order a picker shows them.
    pub const KNOWN: [Self; 6] = [
        Self::Calm,
        Self::Tongues,
        Self::Sheet,
        Self::Jet,
        Self::Smoke,
        Self::Embers,
    ];

    /// The word on the wire.
    pub fn word(&self) -> &str {
        match self {
            Self::Calm => "calm",
            Self::Tongues => "tongues",
            Self::Sheet => "sheet",
            Self::Jet => "jet",
            Self::Smoke => "smoke",
            Self::Embers => "embers",
            Self::Other(word) => word,
        }
    }

    /// Whether this book is standing flames, rather than something an emitter
    /// lets go piece by piece.
    pub fn stands(&self) -> bool {
        matches!(self, Self::Calm | Self::Tongues | Self::Sheet | Self::Jet)
    }
}

impl From<String> for FireBookName {
    fn from(word: String) -> Self {
        Self::KNOWN
            .into_iter()
            .find(|known| known.word() == word)
            .unwrap_or(Self::Other(word))
    }
}

impl From<FireBookName> for String {
    fn from(name: FireBookName) -> Self {
        match name {
            FireBookName::Other(word) => word,
            known => known.word().to_owned(),
        }
    }
}

/// How an emitter's fire is drawn - see the module docs. Every field is left
/// off the wire at its default, so the plainest fire is `"fire": {}`.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct FireLook {
    /// Which book it is drawn from.
    pub book: FireBookName,
    /// How many flames stand together (1 to 8). Standing flames only, as are
    /// [`Self::size`], [`Self::spread`] and [`Self::pace`].
    pub count: u32,
    /// The tallest flame's picture, width and height (m), before the item's
    /// own scale. The flame fills most of it and leaps to its top.
    pub size: Fp2,
    /// How far from the middle the other flames stand (m).
    pub spread: Fp,
    /// How fast it burns, as a share of its natural speed.
    pub pace: Fp,
    /// How bright, as a multiple of plain white. Well over 1 is what makes a
    /// flame shine by day and glow at night; for smoke it is how strongly the
    /// fire lights its underside.
    pub strength: Fp,
    /// The colour where a flame thins into air, linear light as every
    /// emitter colour is. An ember's last colour.
    pub rim: Fp3,
    /// The colour of its body, and of the firelight under smoke.
    pub body: Fp3,
    /// The colour of its hottest place. An ember's first colour.
    pub heart: Fp3,
    /// How much of what stands behind it a full flame hides (0 to 1). At 0 it
    /// only adds light, and is lost before a bright wall.
    pub cover: Fp,
}

impl Default for FireLook {
    fn default() -> Self {
        // Burning wood, as `symbios_texture::fire_book::FlameColours::FIRE`
        // has it. Written out: a wire default may not move when a crate's
        // constant does.
        Self {
            book: FireBookName::Tongues,
            count: 3,
            size: Fp2([0.8, 1.5]),
            spread: Fp(0.15),
            pace: Fp(1.0),
            strength: Fp(2.5),
            rim: Fp3([0.85, 0.12, 0.006]),
            body: Fp3([1.0, 0.30, 0.025]),
            heart: Fp3([1.0, 0.72, 0.24]),
            cover: Fp(1.0),
        }
    }
}

crate::pds::serde_util::impl_default_eliding_serialize!(FireLook {
    book,
    count,
    size,
    spread,
    pace,
    strength,
    rim,
    body,
    heart,
    cover,
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::ParticleParams;
    use crate::pds::sanitize::Sanitize;

    /// The plainest fire is an empty object, and reads back as itself.
    #[test]
    fn a_default_fire_writes_nothing_but_its_key() {
        let mut params = ParticleParams::default();
        assert!(
            serde_json::to_value(&params)
                .expect("writes")
                .get("fire")
                .is_none(),
            "an emitter without a fire keeps its bytes"
        );
        params.fire = Some(Box::default());
        let wire = serde_json::to_value(&params).expect("writes");
        assert_eq!(wire["fire"], serde_json::json!({}));
        let back: ParticleParams = serde_json::from_value(wire).expect("reads");
        assert_eq!(back, params);
    }

    /// Each book's word reads back as the book, and a newer client's word is
    /// written back as it was read.
    #[test]
    fn a_book_is_a_word_and_an_unknown_word_is_kept() {
        for book in FireBookName::KNOWN {
            let wire = serde_json::to_value(&book).expect("writes");
            assert_eq!(wire, serde_json::json!(book.word()));
            assert_eq!(
                serde_json::from_value::<FireBookName>(wire).expect("reads"),
                book
            );
        }
        let newer: FireLook =
            serde_json::from_value(serde_json::json!({ "book": "plasma" })).expect("reads");
        assert_eq!(newer.book, FireBookName::Other("plasma".into()));
        assert_eq!(
            serde_json::to_value(&newer).expect("writes"),
            serde_json::json!({ "book": "plasma" })
        );
    }

    /// A client from before the books skips the key: what it reads is the
    /// emitter it always drew.
    #[test]
    fn the_rest_of_the_emitter_is_what_it_was_without_the_fire() {
        let plain = ParticleParams {
            rate_per_second: Fp(9.0),
            ..Default::default()
        };
        let burning = ParticleParams {
            fire: Some(Box::default()),
            ..plain.clone()
        };
        let mut wire = serde_json::to_value(&burning).expect("writes");
        wire.as_object_mut().expect("an object").remove("fire");
        assert_eq!(wire, serde_json::to_value(&plain).expect("writes"));
    }

    /// Whatever a record says, what is drawn is bounded.
    #[test]
    fn a_hostile_fire_is_held_to_its_bounds() {
        let mut params = ParticleParams {
            fire: Some(Box::new(FireLook {
                book: FireBookName::Other("x".repeat(10_000)),
                count: u32::MAX,
                size: Fp2([f32::NAN, 1.0e9]),
                spread: Fp(-4.0),
                pace: Fp(f32::INFINITY),
                strength: Fp(1.0e6),
                rim: Fp3([-1.0, 2.0, f32::NAN]),
                cover: Fp(7.0),
                ..Default::default()
            })),
            ..Default::default()
        };
        params.sanitize();
        let once = params.clone();
        let fire = params.fire.as_deref().expect("still a fire");
        assert!(fire.book.word().len() <= 32);
        assert!((1..=8).contains(&fire.count));
        assert!(fire.size.0.iter().all(|m| (0.01..=40.0).contains(m)));
        assert_eq!(fire.spread.0, 0.0);
        assert!(fire.pace.0.is_finite() && fire.strength.0 <= 8.0);
        assert!(fire.rim.0.iter().all(|c| (0.0..=1.0).contains(c)));
        assert_eq!(fire.cover.0, 1.0);
        params.sanitize();
        assert_eq!(params, once, "and holding it again changes nothing");
    }
}
