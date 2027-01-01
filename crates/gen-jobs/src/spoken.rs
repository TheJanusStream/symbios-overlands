//! One thing somebody says, as a job: an animal's call, a murmured sentence, a hello
//! ([`crate::voice`]), baked to a clip.

use serde::{Deserialize, Serialize};

use crate::voice::{self, Say};

/// One thing somebody says. The same line is the same clip, for whoever says it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Line {
    /// The call of the animal called `who`, in one of its takes.
    Call { who: String, say: Say, take: u8 },
    /// A sentence nobody understands, by one of the voices people have.
    Murmur { speaker: u8, line: u8 },
    /// A short hello.
    Hello { speaker: u8 },
}

impl Line {
    /// It as the bytes of a WAV file; empty where there is nothing to hear.
    pub(crate) fn bake(&self) -> Vec<u8> {
        let samples = match self {
            Line::Call { who, say, take } => voice::call(who, *say, *take),
            Line::Murmur { speaker, line } => voice::murmur(*speaker, *line),
            Line::Hello { speaker } => voice::hello(*speaker),
        };
        samples.map_or_else(Vec::new, |samples| {
            symbios_audio::samples_to_wav_bytes_pcm16(&samples, voice::RATE)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A call is a clip, and who is not known says nothing.
    #[test]
    fn a_line_bakes_to_a_clip_or_to_nothing() {
        let call = |who: &str| {
            Line::Call {
                who: who.into(),
                say: Say::Idle,
                take: 0,
            }
            .bake()
        };
        assert!(call("sheep").len() > 10_000);
        assert!(call("snark").is_empty());
        let murmur = Line::Murmur {
            speaker: 1,
            line: 2,
        }
        .bake();
        assert_eq!(&murmur[..4], b"RIFF");
    }
}
