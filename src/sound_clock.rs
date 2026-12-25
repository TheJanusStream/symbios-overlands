//! Where a looping sound stands now, read off the wall clock.
//!
//! Every sound the world loops for itself - a bell, a fiddler, the surf, the
//! air - stands at a place that follows from the time of day alone, so two
//! visitors who stand together hear the same stroke of the same bell, and a
//! fiddler one walks back to has played on instead of beginning again. A
//! sound may also rest between two passes ([`crate::pds::SoundRest`]): how
//! long follows from the clock and the node's own seed, never from chance,
//! for the same reason.
//!
//! [`SoundClock`] is the arithmetic, and touches nothing: a function of the
//! time, with no state, so a player may ask at any moment. The two players
//! read it their own way:
//!
//! - **The browser** (`web_audio`, built for it alone) starts its loops at the place and
//!   arms one source per pass of a sound that rests.
//! - **The desktop** plays through bevy_audio, whose loop can only begin
//!   where it repeats from, and keeps a decoded copy of the whole clip to do
//!   it. `claim_clocked_players` hands such a player to a source of our own
//!   first ([`ClockedClip`]), which reads the baked WAV in place - so a loop
//!   costs no copy - and begins anywhere.
//!
//! Only a sound baked here has a clock: its length is known to the sample
//! from its own bytes, on every machine alike. A clip fetched from a link
//! loops from its start, as it always has.

use std::ops::Range;

use bevy::prelude::*;

/// How a clocked sound starts when it starts in the middle: over this long,
/// in seconds, so the first sample heard is not a click.
pub(crate) const EASE_IN_SECS: f64 = 0.25;

/// The ends of a sound that rests, in seconds, faded in its bytes when it is
/// baked ([`soften_ends`]): it comes out of silence and goes back into it.
pub(crate) const REST_EDGE_SECS: f64 = 0.02;

/// Where a looping sound stands at any time - see the module docs. On the
/// player's entity beside its `AudioPlayer`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SoundClock {
    /// What sets this sound apart from another of the same length, read from
    /// the record so that every visitor has the same one.
    seed: u64,
    /// Where in the clip each pass begins, in seconds: a loop's start, 0 for
    /// a sound that rests, which is played whole.
    from: f64,
    /// How long one pass is, in seconds.
    len: f64,
    /// The least and the most silence between two passes, in seconds.
    rest: Option<(f64, f64)>,
}

/// Where a sound stands at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// It sounds: at this second of its clip, in this pass of it.
    Sounding { at: f64, pass: i64 },
    /// It rests, for this many seconds more, before this pass.
    Resting { left: f64, pass: i64 },
}

impl SoundClock {
    /// A clip `secs` long that repeats from `from` on without a gap. `None`
    /// for one with nothing to repeat.
    pub fn looping(seed: u64, from: f64, secs: f64) -> Option<Self> {
        let len = secs - from;
        (from >= 0.0 && len.is_finite() && len >= 1e-3).then_some(Self {
            seed,
            from,
            len,
            rest: None,
        })
    }

    /// A clip `secs` long that is played whole, then is silent for `least`
    /// to `most` seconds.
    pub fn resting(seed: u64, secs: f64, (least, most): (f64, f64)) -> Option<Self> {
        let ordered = 0.0 <= least && least <= most && most.is_finite();
        let whole = Self::looping(seed, 0.0, secs)?;
        ordered.then_some(Self {
            rest: Some((least, most)),
            ..whole
        })
    }

    /// Whether it rests between two passes.
    pub fn rests(&self) -> bool {
        self.rest.is_some()
    }

    /// The part of its clip a pass plays, in seconds.
    pub fn window(&self) -> Range<f64> {
        self.from..self.from + self.len
    }

    /// From one pass to the next, on average, in seconds.
    fn slot(&self) -> f64 {
        self.len + self.rest.map_or(0.0, |(least, most)| (least + most) / 2.0)
    }

    /// When pass `pass` begins, in seconds since 1970 began.
    ///
    /// Every pass has a slot of one length, and begins a little before or
    /// after its slot does, by a draw of its own. Neighbours draw at most a
    /// quarter of `most - least` each, so the silence between them never
    /// leaves `least..=most`; and since no pass depends on the one before,
    /// anybody can work out this one without counting through the others.
    pub fn starts(&self, pass: i64) -> f64 {
        let slot = self.slot();
        let swing = self.rest.map_or(0.0, |(least, most)| (most - least) / 4.0);
        let draw = unit(splitmix64(self.seed ^ pass as u64)) * 2.0 - 1.0;
        pass as f64 * slot + swing * draw - unit(splitmix64(!self.seed)) * slot
    }

    /// Where it stands `unix` seconds after 1970 began.
    pub fn place(&self, unix: f64) -> Place {
        let near = ((unix - self.starts(0)) / self.slot()).floor() as i64;
        // A pass may begin a little before its slot or after it, so the one
        // under way, or the next, is this slot's or a neighbour's.
        for pass in near - 1..=near + 2 {
            let into = unix - self.starts(pass);
            if into < 0.0 {
                return Place::Resting { left: -into, pass };
            }
            if into < self.len {
                return Place::Sounding {
                    at: self.from + into,
                    pass,
                };
            }
        }
        // Only a clock that is not a number comes here.
        Place::Resting {
            left: self.slot(),
            pass: near,
        }
    }

    /// What comes once pass `pass` has played to its end, at `unix`: the rest
    /// before the next one. Always the next one - a player whose own clock
    /// runs a hair fast would else be told to play the last hundredth of this
    /// one again - unless that is long over too, as after the machine slept:
    /// then wherever the clock stands.
    pub fn after(&self, pass: i64, unix: f64) -> Place {
        let left = self.starts(pass + 1) - unix;
        if left < -self.len || left > self.slot() * 2.0 {
            return self.place(unix);
        }
        Place::Resting {
            left: left.max(0.0),
            pass: pass + 1,
        }
    }

    /// How long it is silent from `unix` on, in seconds: 0 while it sounds.
    pub fn silent_for(&self, unix: f64) -> f64 {
        match self.place(unix) {
            Place::Resting { left, .. } if self.rests() => left,
            _ => 0.0,
        }
    }
}

/// A draw in 0..1 from 64 bits.
fn unit(bits: u64) -> f64 {
    (bits >> 11) as f64 / (1u64 << 53) as f64
}

fn splitmix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// What a 16-bit WAV file holds, and where in its bytes: what our own bakes
/// write.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Pcm16 {
    pub(crate) rate: u32,
    pub(crate) channels: u16,
    /// The samples' bytes.
    data: Range<usize>,
}

impl Pcm16 {
    /// Read a WAV file's header. `None` for anything that is not a whole
    /// 16-bit PCM WAV.
    pub(crate) fn of(bytes: &[u8]) -> Option<Self> {
        let four = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
        let two = |at: usize| Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?));
        if bytes.get(..4)? != b"RIFF" || bytes.get(8..12)? != b"WAVE" {
            return None;
        }
        let mut at = 12;
        let mut format = None;
        loop {
            let size = usize::try_from(four(at + 4)?).ok()?;
            let body = at + 8;
            match bytes.get(at..at + 4)? {
                b"fmt " => {
                    let (kind, bits) = (two(body)?, two(body + 14)?);
                    if kind != 1 || bits != 16 {
                        return None;
                    }
                    format = Some((two(body + 2)?, four(body + 4)?));
                }
                b"data" => {
                    let (channels, rate) = format?;
                    let data = body..body.checked_add(size)?;
                    let whole = data.end <= bytes.len() && channels > 0 && rate > 0;
                    return whole.then_some(Self {
                        rate,
                        channels,
                        data,
                    });
                }
                _ => {}
            }
            // A chunk of an odd size has a byte of padding after it.
            at = body.checked_add(size)?.checked_add(size & 1)?;
        }
    }

    /// How many samples each channel holds.
    pub(crate) fn frames(&self) -> usize {
        self.data.len() / 2 / usize::from(self.channels)
    }

    /// Its samples, its channels brought to one, in -1 to 1: for the tools
    /// that listen to a bake. `bytes` is the file this was read from.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn mono(&self, bytes: &[u8]) -> Vec<f32> {
        let channels = usize::from(self.channels);
        bytes[self.data.clone()]
            .chunks_exact(channels * 2)
            .map(|frame| {
                let sum: f32 = frame
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|sample| f32::from(i16::from_le_bytes(*sample)))
                    .sum();
                sum / (channels as f32 * 32_768.0)
            })
            .collect()
    }

    /// How long it lasts, in seconds: the same number on every machine, as
    /// both players' clocks count passes since 1970 in it.
    pub(crate) fn secs(&self) -> f64 {
        self.frames() as f64 / f64::from(self.rate)
    }
}

/// Fade the first and the last [`REST_EDGE_SECS`] of a baked WAV in its
/// bytes, for a sound that rests: a hum cut off, or a tail the bake ended, is
/// a click every time. A clip that is not ours to read is left as it is.
pub(crate) fn soften_ends(bytes: &mut [u8]) {
    let Some(wav) = Pcm16::of(bytes) else {
        return;
    };
    let channels = usize::from(wav.channels);
    let edge = ((REST_EDGE_SECS * f64::from(wav.rate)) as usize).min(wav.frames() / 2);
    for frame in 0..edge {
        let gain = frame as f32 / edge as f32;
        for of in [frame, wav.frames() - 1 - frame] {
            for channel in 0..channels {
                let at = wav.data.start + (of * channels + channel) * 2;
                let sample = i16::from_le_bytes([bytes[at], bytes[at + 1]]);
                let faded = (f32::from(sample) * gain).round() as i16;
                bytes[at..at + 2].copy_from_slice(&faded.to_le_bytes());
            }
        }
    }
}

/// The desktop's player of a clocked sound.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use desktop::{ClockedClip, SoundClockPlugin};

#[cfg(not(target_arch = "wasm32"))]
mod desktop {
    use std::num::{NonZeroU16, NonZeroU32};
    use std::sync::Arc;
    use std::time::Duration;

    use bevy::audio::{
        AddAudioSource, AudioPlayer, AudioSink, AudioSource, Decodable, PlaybackMode,
        PlaybackSettings, SpatialAudioSink,
    };
    use bevy::transform::TransformSystems;

    use super::*;
    use crate::drawn_environment::unix_now;

    /// Plays every clocked sound of the desktop build from its place on the
    /// wall clock.
    pub(crate) struct SoundClockPlugin;

    impl Plugin for SoundClockPlugin {
        fn build(&self, app: &mut App) {
            app.add_audio_source::<ClockedClip>().add_systems(
                PostUpdate,
                claim_clocked_players.before(TransformSystems::Propagate),
            );
        }
    }

    /// A baked clip and the clock it plays by: what bevy_audio is given in
    /// the clip's place.
    #[derive(Asset, TypePath, Clone)]
    pub(crate) struct ClockedClip {
        bytes: Arc<[u8]>,
        wav: Pcm16,
        clock: SoundClock,
    }

    /// A clocked player bevy_audio has yet to build a sink for.
    type Unclaimed = (
        With<SoundClock>,
        Without<AudioSink>,
        Without<SpatialAudioSink>,
    );

    /// Give every new clocked player a [`ClockedClip`] in place of its clip
    /// before bevy_audio builds its sink, as the browser's player claims its
    /// own (`crate::web_audio`): it runs before transform propagation and
    /// bevy_audio after it. The source never ends and begins where it should,
    /// so bevy_audio is told to play it once, from its start: a loop would
    /// keep every sample it ever played, to repeat them. A clip that cannot
    /// be read in place stays with bevy_audio and loops from its start.
    #[allow(clippy::type_complexity)]
    pub(super) fn claim_clocked_players(
        mut commands: Commands,
        clips: Res<Assets<AudioSource>>,
        mut clocked: ResMut<Assets<ClockedClip>>,
        players: Query<
            (
                Entity,
                &AudioPlayer<AudioSource>,
                &PlaybackSettings,
                &SoundClock,
            ),
            Unclaimed,
        >,
        waiting: Query<(Entity, &PlaybackSettings), (Unclaimed, With<AudioPlayer<ClockedClip>>)>,
    ) {
        let once = |settings: &PlaybackSettings| PlaybackSettings {
            mode: PlaybackMode::Once,
            start_position: None,
            ..*settings
        };
        for (entity, player, settings, clock) in &players {
            let Some(clip) = clips.get(&player.0) else {
                continue;
            };
            let mut entity = commands.entity(entity);
            let Some(wav) = Pcm16::of(&clip.bytes) else {
                entity.try_remove::<SoundClock>();
                continue;
            };
            let clip = clocked.add(ClockedClip {
                bytes: clip.bytes.clone(),
                wav,
                clock: *clock,
            });
            entity
                .try_remove::<AudioPlayer<AudioSource>>()
                .try_insert((AudioPlayer(clip), once(settings)));
        }
        // The voice budget puts a voice's own settings back when it has faded
        // in; without an output device there is still no sink by then.
        for (entity, settings) in &waiting {
            if !matches!(settings.mode, PlaybackMode::Once) {
                commands.entity(entity).try_insert(once(settings));
            }
        }
    }

    impl Decodable for ClockedClip {
        type Decoder = ClockedSamples;

        fn decoder(&self) -> ClockedSamples {
            ClockedSamples::new(self.clone(), unix_now)
        }
    }

    /// The samples of a [`ClockedClip`] from now on, without an end.
    pub(crate) struct ClockedSamples {
        clip: ClockedClip,
        now: fn() -> f64,
        /// The next sample to give, counted over all channels.
        next: usize,
        /// The samples a pass plays, counted over all channels.
        pass_samples: Range<usize>,
        /// The pass under way, or the one the silence leads to.
        pass: i64,
        /// Samples of silence still to give before `next`.
        silence: u64,
        /// Samples given since the start, up to the end of the ease.
        eased: u32,
        ease: u32,
    }

    impl ClockedSamples {
        pub(super) fn new(clip: ClockedClip, now: fn() -> f64) -> Self {
            let window = clip.clock.window();
            let sample = |secs: f64| {
                let frame = (secs * f64::from(clip.wav.rate)).round() as usize;
                frame.min(clip.wav.frames()) * usize::from(clip.wav.channels)
            };
            let pass_samples = sample(window.start)..sample(window.end);
            let ease =
                (EASE_IN_SECS * f64::from(clip.wav.rate)) as u32 * u32::from(clip.wav.channels);
            let place = clip.clock.place(now());
            let mut samples = Self {
                next: 0,
                pass_samples,
                pass: 0,
                silence: 0,
                eased: ease,
                ease,
                now,
                clip,
            };
            samples.go_to(place);
            samples
        }

        /// Go on from `place`: softly from the middle of a pass, or after a
        /// silence in whole frames, so the channels stay in their order.
        fn go_to(&mut self, place: Place) {
            let channels = usize::from(self.clip.wav.channels);
            let frames = |secs: f64| (secs * f64::from(self.clip.wav.rate)).round() as usize;
            match place {
                Place::Sounding { at, pass } => {
                    let at = frames(at) * channels;
                    self.next = at.clamp(self.pass_samples.start, self.pass_samples.end);
                    self.silence = 0;
                    self.eased = 0;
                    self.pass = pass;
                }
                // A pass is baked to come out of silence by itself.
                Place::Resting { left, pass } => {
                    self.next = self.pass_samples.start;
                    self.silence = (frames(left) * channels) as u64;
                    self.eased = self.ease;
                    self.pass = pass;
                }
            }
        }

        fn sample(&self, at: usize) -> f32 {
            let at = self.clip.wav.data.start + at * 2;
            let pair = [self.clip.bytes[at], self.clip.bytes[at + 1]];
            f32::from(i16::from_le_bytes(pair)) / 32_768.0
        }
    }

    impl Iterator for ClockedSamples {
        type Item = f32;

        fn next(&mut self) -> Option<f32> {
            if self.pass_samples.is_empty() {
                return None;
            }
            if self.silence > 0 {
                self.silence -= 1;
                return Some(0.0);
            }
            if self.next >= self.pass_samples.end {
                self.next = self.pass_samples.start;
                if self.clip.clock.rests() {
                    // The clock is asked again after every pass, so a device
                    // whose own clock runs a little fast never drifts away
                    // from what the others hear.
                    self.go_to(self.clip.clock.after(self.pass, (self.now)()));
                    if self.silence > 0 {
                        self.silence -= 1;
                        return Some(0.0);
                    }
                }
            }
            let mut out = self.sample(self.next);
            self.next += 1;
            if self.eased < self.ease {
                out *= self.eased as f32 / self.ease as f32;
                self.eased += 1;
            }
            Some(out)
        }
    }

    impl rodio::Source for ClockedSamples {
        fn current_span_len(&self) -> Option<usize> {
            None
        }

        fn channels(&self) -> NonZeroU16 {
            NonZeroU16::new(self.clip.wav.channels).unwrap_or(NonZeroU16::MIN)
        }

        fn sample_rate(&self) -> NonZeroU32 {
            NonZeroU32::new(self.clip.wav.rate).unwrap_or(NonZeroU32::MIN)
        }

        fn total_duration(&self) -> Option<Duration> {
            None
        }
    }

    #[cfg(test)]
    impl ClockedClip {
        pub(super) fn new(bytes: Vec<u8>, clock: SoundClock) -> Self {
            Self {
                wav: Pcm16::of(&bytes).expect("a WAV of ours"),
                bytes: bytes.into(),
                clock,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::desktop::*;
    use super::*;
    use bevy::audio::{AudioPlayer, AudioSource, PlaybackMode, PlaybackSettings};

    /// A day in 2026, as the clock counts it.
    const TODAY: f64 = 1_798_200_000.0;

    /// A WAV of 16-bit samples at 22.05 kHz.
    fn wav(channels: u16, samples: &[i16]) -> Vec<u8> {
        let mut bytes = std::io::Cursor::new(Vec::new());
        let spec = hound::WavSpec {
            channels,
            sample_rate: 22_050,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::new(&mut bytes, spec).expect("a writer");
        for sample in samples {
            writer.write_sample(*sample).expect("a sample");
        }
        writer.finalize().expect("a file");
        bytes.into_inner()
    }

    #[test]
    fn a_loop_stands_at_one_place_for_everybody_and_moves_on_with_the_clock() {
        let clock = SoundClock::looping(7, 2.0, 39.0).expect("a loop");
        let Place::Sounding { at, .. } = clock.place(TODAY) else {
            panic!("a loop always sounds");
        };
        assert!(clock.window().contains(&at));
        for later in [0.5, 11.0, 36.9, 37.0, 3_700.25] {
            let Place::Sounding { at: then, .. } = clock.place(TODAY + later) else {
                panic!("a loop always sounds");
            };
            let want = 2.0 + (at - 2.0 + later).rem_euclid(37.0);
            assert!(
                (then - want).abs() < 1e-5,
                "{later} s on: {then}, not {want}"
            );
        }
        let other = SoundClock::looping(8, 2.0, 39.0).expect("a loop");
        assert_ne!(
            other.place(TODAY),
            clock.place(TODAY),
            "two of one length stand apart"
        );
    }

    #[test]
    fn a_rest_is_never_shorter_or_longer_than_asked_and_never_the_same_twice() {
        let clock = SoundClock::resting(3, 40.0, (120.0, 240.0)).expect("a clock");
        let rests: Vec<f64> = (0..500)
            .map(|pass| clock.starts(pass + 1) - clock.starts(pass) - 40.0)
            .collect();
        assert!(rests.iter().all(|rest| (120.0..=240.0).contains(rest)));
        let spread = rests.iter().fold((f64::MAX, f64::MIN), |(lo, hi), rest| {
            (lo.min(*rest), hi.max(*rest))
        });
        assert!(spread.0 < 135.0 && spread.1 > 225.0, "{spread:?}");
    }

    #[test]
    fn the_place_agrees_with_when_the_passes_start() {
        let clock = SoundClock::resting(11, 5.0, (1.0, 30.0)).expect("a clock");
        let (Place::Sounding { pass, .. } | Place::Resting { pass, .. }) = clock.place(TODAY);
        for pass in pass..pass + 40 {
            let start = clock.starts(pass);
            let near = |place: Place, want: Place| {
                let (Place::Sounding { at: a, pass: p } | Place::Resting { left: a, pass: p }) =
                    place;
                let (Place::Sounding { at: b, pass: q } | Place::Resting { left: b, pass: q }) =
                    want;
                assert_eq!(
                    std::mem::discriminant(&place),
                    std::mem::discriminant(&want),
                    "{place:?} {want:?}"
                );
                assert!(p == q && (a - b).abs() < 1e-5, "{place:?} {want:?}");
            };
            near(clock.place(start - 0.5), Place::Resting { left: 0.5, pass });
            near(clock.place(start + 2.0), Place::Sounding { at: 2.0, pass });
            assert_eq!(clock.silent_for(start + 2.0), 0.0);
            assert!((clock.silent_for(start - 0.75) - 0.75).abs() < 1e-5);
        }
    }

    #[test]
    fn after_a_pass_comes_the_next_one_however_the_players_clock_runs() {
        let clock = SoundClock::resting(11, 5.0, (10.0, 30.0)).expect("a clock");
        let (Place::Sounding { pass, .. } | Place::Resting { pass, .. }) = clock.place(TODAY);
        let end = clock.starts(pass) + 5.0;
        for off in [-0.05, 0.0, 0.05] {
            let Place::Resting { left, pass: next } = clock.after(pass, end + off) else {
                panic!("a pass is followed by its rest");
            };
            assert_eq!(next, pass + 1);
            assert!((left - (clock.starts(pass + 1) - end - off)).abs() < 1e-5);
        }
        // The machine slept for an hour: on from where everybody else is.
        let woken = end + 3_600.0;
        assert_eq!(clock.after(pass, woken), clock.place(woken));
    }

    #[test]
    fn nothing_to_repeat_has_no_clock() {
        assert_eq!(SoundClock::looping(1, 2.0, 2.0), None);
        assert_eq!(SoundClock::looping(1, 0.0, f64::NAN), None);
        assert_eq!(SoundClock::resting(1, 5.0, (3.0, 2.0)), None);
        assert_eq!(SoundClock::resting(1, 5.0, (0.0, f64::INFINITY)), None);
    }

    #[test]
    fn our_own_wav_is_read_and_anything_else_is_not() {
        let bytes = wav(2, &[1, 2, 3, 4, 5, 6]);
        let read = Pcm16::of(&bytes).expect("a WAV");
        assert_eq!((read.rate, read.channels, read.frames()), (22_050, 2, 3));
        assert_eq!(Pcm16::of(&bytes[..bytes.len() - 1]), None, "cut short");
        assert_eq!(Pcm16::of(b"OggS and so on, long enough to look"), None);
        assert_eq!(Pcm16::of(&[]), None);
        // A header that claims more than there is.
        let mut liar = bytes.clone();
        let at = liar.windows(4).position(|c| c == b"data").expect("data") + 4;
        liar[at..at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(Pcm16::of(&liar), None);
    }

    #[test]
    fn the_ends_of_a_sound_that_rests_come_out_of_silence() {
        let mut bytes = wav(1, &[10_000; 22_050]);
        soften_ends(&mut bytes);
        let read = Pcm16::of(&bytes).expect("still a WAV");
        let sample = |at: usize| {
            let at = read.data.start + at * 2;
            i16::from_le_bytes([bytes[at], bytes[at + 1]])
        };
        assert_eq!((sample(0), sample(22_049)), (0, 0));
        assert_eq!((sample(441), sample(11_000)), (10_000, 10_000));
        let steps = (1..22_050).map(|i| (sample(i) - sample(i - 1)).abs()).max();
        assert!(steps < Some(30), "no step left: {steps:?}");
    }

    /// The samples a desktop player gives for a clip of 0, 1, 2 ..., with a
    /// clock that stands still at `now`.
    fn counted(clock: SoundClock, frames: i16, now: fn() -> f64) -> ClockedSamples {
        let clip = wav(1, &(0..frames).collect::<Vec<_>>());
        ClockedSamples::new(ClockedClip::new(clip, clock), now)
    }

    #[test]
    fn the_desktop_starts_a_loop_at_its_place_and_goes_round_it() {
        let rate = 22_050.0;
        let clock = SoundClock::looping(5, 100.0 / rate, 1_100.0 / rate).expect("a loop");
        let Place::Sounding { at, .. } = clock.place(TODAY) else {
            panic!("a loop always sounds");
        };
        let first = (at * rate).round() as i32;
        // Past the ease, so the samples are the clip's own.
        let skip = (EASE_IN_SECS * rate) as usize;
        let heard: Vec<i32> = counted(clock, 1_100, || TODAY)
            .skip(skip)
            .take(3_000)
            .map(|x| (x * 32_768.0).round() as i32)
            .collect();
        for (i, sample) in heard.iter().enumerate() {
            let want = 100 + (first - 100 + (skip + i) as i32).rem_euclid(1_000);
            assert_eq!(*sample, want, "sample {i}");
        }
    }

    #[test]
    fn the_desktop_waits_out_the_rest_and_plays_the_whole_pass() {
        // Passes of a hundredth of a second, a fifth of a second apart.
        let clock = SoundClock::resting(9, 220.0 / 22_050.0, (0.2, 0.2)).expect("a clock");
        let left = match clock.place(TODAY) {
            Place::Resting { left, .. } => left,
            Place::Sounding { .. } => panic!("pick a seed that rests today"),
        };
        let quiet = (left * 22_050.0).round() as usize;
        let mut heard = counted(clock, 220, || TODAY);
        assert!(heard.by_ref().take(quiet).all(|x| x == 0.0), "it rests");
        let pass: Vec<i32> = heard
            .by_ref()
            .take(220)
            .map(|x| (x * 32_768.0).round() as i32)
            .collect();
        assert_eq!(pass, (0..220).collect::<Vec<_>>(), "a pass from its start");
        assert_eq!(heard.next(), Some(0.0), "and then it rests again");
    }

    /// A clocked player is handed to the desktop's own source, once, and
    /// bevy_audio is told not to loop it; one whose bytes are not ours to
    /// read keeps its clip and loses its clock.
    #[test]
    fn a_clocked_player_is_claimed_before_bevy_audio_sees_it() {
        let mut app = App::new();
        app.init_resource::<Assets<AudioSource>>()
            .init_resource::<Assets<ClockedClip>>()
            .add_systems(Update, claim_clocked_players);
        let mut clip = |bytes: Vec<u8>| {
            app.world_mut()
                .resource_mut::<Assets<AudioSource>>()
                .add(AudioSource {
                    bytes: bytes.into(),
                })
        };
        let (ours, theirs) = (clip(wav(1, &[1; 22_050])), clip(vec![0; 64]));
        let settings = PlaybackSettings {
            start_position: Some(std::time::Duration::from_millis(100)),
            ..PlaybackSettings::LOOP
        };
        let clock = SoundClock::looping(1, 0.1, 1.0).expect("a loop");
        let spawn = |app: &mut App, clip: &Handle<AudioSource>| {
            app.world_mut()
                .spawn((AudioPlayer::new(clip.clone()), settings, clock))
                .id()
        };
        let (ours, theirs) = (spawn(&mut app, &ours), spawn(&mut app, &theirs));
        app.update();
        let entity = app.world().entity(ours);
        assert!(entity.contains::<AudioPlayer<ClockedClip>>());
        assert!(!entity.contains::<AudioPlayer<AudioSource>>());
        let played = entity.get::<PlaybackSettings>().expect("settings");
        assert!(matches!(played.mode, PlaybackMode::Once));
        assert_eq!(played.start_position, None);
        let entity = app.world().entity(theirs);
        assert!(entity.contains::<AudioPlayer<AudioSource>>());
        assert!(!entity.contains::<SoundClock>());

        // The settings a voice budget puts back are turned again.
        app.world_mut().entity_mut(ours).insert(settings);
        app.update();
        let played = app.world().get::<PlaybackSettings>(ours).expect("settings");
        assert!(matches!(played.mode, PlaybackMode::Once));
        assert_eq!(app.world().resource::<Assets<ClockedClip>>().len(), 1);
    }
}
