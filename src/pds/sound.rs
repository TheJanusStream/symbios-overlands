//! How a generator node's sound carries: how far it is heard at full
//! strength, and how long it is silent between two passes.
//!
//! A node's `audio` says what sounds there; its `sound` says how. Both parts
//! are optional and left off the wire at their default, so a node saved
//! before they existed keeps its bytes. A client built before them ignores
//! the key, plays the sound over and over at the old reach, and drops the key
//! if it saves the node; so nothing here is a new `$type`, which would stop
//! such a client from saving the world at all (#1111).
//!
//! The rests are not chance: each is worked out from the shared clock and
//! the node's own place in the record ([`crate::sound_clock`]), so two
//! visitors who stand together hear the bell strike at the same moment.

use serde::{Deserialize, Serialize};

use super::types::Fp;

/// How far a sound with no reach of its own is heard at full strength (m):
/// what every sounding thing had before `reach` was a number.
pub const DEFAULT_REACH_M: f32 = 4.0;

/// How a node's sound carries - see the module docs.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct SoundCarry {
    /// Heard at full strength this far from the node (m), and past it four
    /// times fainter with every doubling, so gone at about ten times as far:
    /// a cricket 5 m, a piano behind a door 11 m, a church bell 30 m, the
    /// sea 60 m.
    pub reach: Fp,
    /// The silence between two passes; `None` (left off the wire) plays the
    /// sound over and over.
    pub rest: Option<SoundRest>,
}

/// The silence between two passes of a sound, in seconds: each one lies
/// somewhere between `least` and `most`, drawn anew for every pass.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct SoundRest {
    #[serde(default)]
    pub least: Fp,
    #[serde(default)]
    pub most: Fp,
}

impl Default for SoundCarry {
    fn default() -> Self {
        Self {
            reach: Fp(DEFAULT_REACH_M),
            rest: None,
        }
    }
}

crate::pds::serde_util::impl_default_eliding_serialize!(SoundCarry { reach, rest });

impl SoundCarry {
    /// A sound heard at full strength `reach` metres away, over and over.
    pub fn reaching(reach: f32) -> Self {
        Self {
            reach: Fp(reach),
            rest: None,
        }
    }

    /// The same with a silence of `least` to `most` seconds between passes.
    pub fn resting(self, least: f32, most: f32) -> Self {
        Self {
            rest: Some(SoundRest {
                least: Fp(least),
                most: Fp(most),
            }),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::Generator;

    fn wire(value: &impl Serialize) -> String {
        serde_json::to_string(value).expect("encodes")
    }

    /// A node without the numbers writes no key, so every record saved
    /// before them keeps its bytes; and a node with them round-trips.
    #[test]
    fn a_node_writes_how_its_sound_carries_only_when_it_says_so() {
        let mut node = Generator::default_cuboid();
        let plain = wire(&node);
        assert!(!plain.contains("sound"), "{plain}");
        node.sound = Some(SoundCarry::reaching(30.0).resting(120.0, 240.0));
        let text = wire(&node);
        assert!(
            text.contains(r#""sound":{"reach":300000,"rest":{"least":1200000,"most":2400000}}"#),
            "{text}"
        );
        let back: Generator = serde_json::from_str(&text).expect("decodes");
        assert_eq!(back, node);
        let old: Generator = serde_json::from_str(&plain).expect("decodes");
        assert_eq!(old.sound, None);
        assert_eq!(wire(&SoundCarry::default()), "{}");
    }

    /// A client built before the numbers - the node without the field -
    /// reads such a node, keeps its sound, and can write it back.
    #[test]
    fn an_older_program_opens_and_saves_such_a_node() {
        #[derive(Serialize, Deserialize)]
        struct OldNode {
            #[serde(flatten)]
            kind: crate::pds::GeneratorKind,
            #[serde(default)]
            audio: crate::pds::SovereignAudioConfig,
        }
        let node = Generator {
            audio: crate::pds::SovereignAudioConfig::Patch {
                patch: Default::default(),
            },
            sound: Some(SoundCarry::reaching(30.0).resting(1.0, 2.0)),
            ..Generator::default_cuboid()
        };
        let old: OldNode = serde_json::from_str(&wire(&node)).expect("an old client decodes it");
        assert_eq!(old.audio, node.audio);
        serde_json::to_string(&old).expect("and saves it");
    }
}
