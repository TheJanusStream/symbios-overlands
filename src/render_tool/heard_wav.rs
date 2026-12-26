//! `--heard-wav`: what a visitor hears where they land, mixed to a stereo
//! WAV file without a render.
//!
//! [`super::ambient_wav`] writes the world's one track. Since that is only
//! the air, and all the rest sounds from where it stands, the track alone no
//! longer says what a world sounds like. This mode adds it up: the bed, and
//! every sounding thing of the world's placements at its place, its distance
//! and its moment.
//!
//! The clips are the game's own bakes and the moments the game's own clock
//! ([`crate::sound_clock`]). The mixing is a model of the game's: a source is
//! at full strength out to its reach and past it falls with the square of the
//! distance, and it is panned with equal power by its bearing off the way the
//! landing looks. It leaves out what the model does not hold: the sounds of
//! scattered things and of grids (counted in the summary), the weather's, a
//! vehicle's, and the voice budget, which stops mixing the quietest once more
//! than its number sound at once.

use std::path::Path;

use bevy::math::Vec3;
use bevy::prelude::{GlobalTransform, Transform};
use serde_json::json;

use crate::pds::{Generator, Placement, RoomRecord, SovereignAudioConfig};
use crate::sound_bake::construct_bake_job;
use crate::sound_clock::{Pcm16, Place, SoundClock, soften_ends};
use crate::world_builder::spatial_audio::Emitter;

/// The mix's own rate.
const RATE: u32 = 44_100;

/// One sound in the mix.
struct Source {
    name: String,
    /// Metres right and ahead of the visitor; none for the bed.
    at: Option<[f32; 2]>,
    away: f32,
    reach: f32,
    clip: Clip,
    clock: SoundClock,
    bake_ms: u128,
}

struct Clip {
    samples: Vec<f32>,
    rate: u32,
    secs: f64,
}

/// `--heard-wav PATH`: write the mix and print the summary, or say what went
/// wrong and exit 2. `secs` long, from `from` seconds since 1970 on, `ahead`
/// metres on from the landing the way it looks.
pub(super) fn print_heard_wav(record: &RoomRecord, path: &str, secs: f32, from: f64, ahead: f32) {
    match write_heard(record, Path::new(path), secs, from, ahead) {
        Ok(summary) => println!("{summary}"),
        Err(why) => {
            eprintln!("--heard-wav: {why}");
            std::process::exit(2);
        }
    }
}

fn write_heard(
    record: &RoomRecord,
    path: &Path,
    secs: f32,
    from: f64,
    ahead: f32,
) -> Result<serde_json::Value, String> {
    let (sources, left_out) = sources_of(record, ahead);
    if sources.is_empty() {
        return Err("nothing in this world makes a sound".into());
    }
    let frames = (secs.clamp(1.0, 1_800.0) * RATE as f32) as usize;
    let mut mix = vec![[0.0f32; 2]; frames];
    for source in &sources {
        add(source, from, &mut mix);
    }
    std::fs::write(path, stereo_wav(&mix)).map_err(|e| format!("write {}: {e}", path.display()))?;
    let round = |x: f32| f64::from((x * 10.0).round() / 10.0);
    Ok(json!({
        "wav": path.display().to_string(),
        "seconds": frames as f64 / f64::from(RATE),
        "scattered_or_gridded_left_out": left_out,
        "sources": sources
            .iter()
            .map(|source| {
                let gain = gain(source.away, source.reach);
                json!({
                    "name": source.name,
                    "right_ahead_m": source.at.map(|at| at.map(round)),
                    "away_m": round(source.away),
                    "reach_m": round(source.reach),
                    "down_db": round(-20.0 * gain.log10()),
                    "loudest_db": round(loudest_db(&source.clip)),
                    "clip_s": (source.clip.secs * 10.0).round() / 10.0,
                    "rests": source.clock.rests(),
                    "bake_ms": source.bake_ms as u64,
                })
            })
            .collect::<Vec<_>>(),
    }))
}

/// Everything in `record` that a visitor hears, and how many placements the
/// model leaves out.
fn sources_of(record: &RoomRecord, ahead: f32) -> (Vec<Source>, usize) {
    let mut sources = Vec::new();
    let mut left_out = 0;
    let bed = &record.environment.ambient_audio;
    if let Some((clip, bake_ms)) = crate::loading::ambient_bake_job(bed).and_then(bake) {
        let start = crate::world_builder::spatial_audio::baked_loop_start(bed);
        let start = start.map_or(0.0, |start| start.as_secs_f64());
        if let Some(clock) = SoundClock::looping(0, start, clip.secs) {
            sources.push(Source {
                name: "the air".into(),
                at: None,
                away: 0.0,
                reach: 1.0,
                clip,
                clock,
                bake_ms,
            });
        }
    }
    let (landing, yaw) = record
        .default_landing
        .as_ref()
        .map_or(([0.0; 2], 0.0), |landing| {
            (landing.pos.0, landing.yaw_deg.0.to_radians())
        });
    let ears = Ears {
        at: [
            landing[0] - yaw.sin() * ahead,
            landing[1] - yaw.cos() * ahead,
        ],
        yaw,
    };
    for (index, placement) in record.placements.iter().enumerate() {
        let Placement::Absolute {
            generator_ref,
            transform,
            ..
        } = placement
        else {
            let sounds = placement
                .generator_ref()
                .and_then(|name| record.generators.get(name))
                .is_some_and(sounds);
            left_out += usize::from(sounds);
            continue;
        };
        let Some(generator) = record.generators.get(generator_ref) else {
            continue;
        };
        let stands = GlobalTransform::from(Transform::from(transform));
        hear(
            generator,
            generator_ref,
            stands,
            index as u64,
            &ears,
            &mut sources,
        );
    }
    (sources, left_out)
}

/// Where the visitor stands and looks.
struct Ears {
    at: [f32; 2],
    yaw: f32,
}

fn sounds(generator: &Generator) -> bool {
    !matches!(generator.audio, SovereignAudioConfig::None) || generator.children.iter().any(sounds)
}

/// Add what `node` and its children sound, `node` standing in `parent`.
fn hear(
    node: &Generator,
    name: &str,
    parent: GlobalTransform,
    seed: u64,
    ears: &Ears,
    sources: &mut Vec<Source>,
) {
    let stands = parent * Transform::from(&node.transform);
    // The game seeds a clock off the record's own path; which seed it is
    // matters to no number here, only that no two are the same.
    let seed = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ sources.len() as u64;
    let emitter = Emitter::of(node.sound.as_ref(), seed, false);
    let rests = emitter.rest.is_some();
    if let Some((clip, bake_ms)) = construct_bake_job(&node.audio, rests).and_then(|job| {
        let (mut wav, ms) = bake_wav(job)?;
        if rests {
            soften_ends(&mut wav);
        }
        Some((clip_of(&wav)?, ms))
    }) {
        let start = crate::world_builder::spatial_audio::baked_loop_start(&node.audio);
        if let Some(clock) = emitter.clock(start, clip.secs) {
            let Vec3 { x, z, .. } = stands.translation();
            let (dx, dz) = (x - ears.at[0], z - ears.at[1]);
            let (sin, cos) = ears.yaw.sin_cos();
            sources.push(Source {
                name: name.to_string(),
                at: Some([dx * cos - dz * sin, -dx * sin - dz * cos]),
                away: dx.hypot(dz),
                reach: emitter.reach,
                clip,
                clock,
                bake_ms,
            });
        }
    }
    for child in &node.children {
        hear(child, name, stands, seed ^ 1, ears, sources);
    }
}

fn bake_wav(job: gen_jobs::AudioBakeJob) -> Option<(Vec<u8>, u128)> {
    let began = std::time::Instant::now();
    let gen_jobs::GenResult::Audio(wav) = gen_jobs::GenJob::AudioBake(job).run() else {
        return None;
    };
    Some((wav, began.elapsed().as_millis()))
}

fn bake(job: gen_jobs::AudioBakeJob) -> Option<(Clip, u128)> {
    let (wav, ms) = bake_wav(job)?;
    Some((clip_of(&wav)?, ms))
}

fn clip_of(wav: &[u8]) -> Option<Clip> {
    let pcm = Pcm16::of(wav)?;
    let samples = pcm.mono(wav);
    Some(Clip {
        samples,
        rate: pcm.rate,
        secs: pcm.secs(),
    })
}

/// How much of a source `away` metres off arrives: the game's law.
fn gain(away: f32, reach: f32) -> f32 {
    let scaled = away / reach;
    (1.0 / (scaled * scaled)).min(1.0)
}

/// The loudest 0.4 s of a clip, as decibels under full scale.
fn loudest_db(clip: &Clip) -> f32 {
    let window = (clip.rate as f32 * 0.4) as usize;
    let mut loudest = 0.0f32;
    let mut start = 0;
    while start < clip.samples.len() {
        let end = (start + window).min(clip.samples.len());
        let sum: f32 = clip.samples[start..end].iter().map(|s| s * s).sum();
        loudest = loudest.max(sum / window as f32);
        start += window / 4;
    }
    10.0 * loudest.max(1e-12).log10()
}

/// Add `source` to the mix, which begins at `from` seconds since 1970.
fn add(source: &Source, from: f64, mix: &mut [[f32; 2]]) {
    let (left, right) = match source.at {
        // The bed is in both ears as it is.
        None => (1.0, 1.0),
        Some([right, ahead]) => {
            let gain = gain(source.away, source.reach);
            // Equal power, a bearing behind folded to the front, as a
            // browser's panner does it.
            let mut bearing = right.atan2(ahead);
            let quarter = std::f32::consts::FRAC_PI_2;
            if bearing > quarter {
                bearing = std::f32::consts::PI - bearing;
            } else if bearing < -quarter {
                bearing = -std::f32::consts::PI - bearing;
            }
            let across = (bearing + quarter) / 2.0;
            (gain * across.cos(), gain * across.sin())
        }
    };
    let clip = &source.clip;
    let read = |at: f64| {
        let x = at * f64::from(clip.rate);
        let i = x as usize;
        let t = (x - i as f64) as f32;
        let a = clip.samples.get(i).copied().unwrap_or(0.0);
        let b = clip.samples.get(i + 1).copied().unwrap_or(a);
        a + (b - a) * t
    };
    // The clock is asked once a pass or a rest, not once a sample.
    let mut frame = 0;
    while frame < mix.len() {
        let now = from + frame as f64 / f64::from(RATE);
        match source.clock.place(now) {
            Place::Sounding { at, .. } => {
                let end = source.clock.window().end;
                let last = (((end - at) * f64::from(RATE)).ceil() as usize).max(1);
                for k in 0..last.min(mix.len() - frame) {
                    let sample = read(at + k as f64 / f64::from(RATE));
                    let out = &mut mix[frame + k];
                    *out = [out[0] + sample * left, out[1] + sample * right];
                }
                frame += last;
            }
            Place::Resting { left, .. } => {
                frame += ((left * f64::from(RATE)).ceil() as usize).max(1);
            }
        }
    }
}

fn stereo_wav(mix: &[[f32; 2]]) -> Vec<u8> {
    let bytes = (mix.len() * 4) as u32;
    let mut wav = Vec::with_capacity(44 + mix.len() * 4);
    wav.extend(b"RIFF");
    wav.extend((36 + bytes).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(RATE.to_le_bytes());
    wav.extend((RATE * 4).to_le_bytes());
    wav.extend(4u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(bytes.to_le_bytes());
    for sample in mix.iter().flatten() {
        let sample = (sample.clamp(-1.0, 1.0) * 32_767.0).round() as i16;
        wav.extend(sample.to_le_bytes());
    }
    wav
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_is_whole_within_its_reach_and_a_sixteenth_at_four_times_it() {
        assert_eq!(gain(3.0, 10.0), 1.0);
        assert_eq!(gain(10.0, 10.0), 1.0);
        assert!((gain(40.0, 10.0) - 1.0 / 16.0).abs() < 1e-6);
    }

    #[test]
    fn a_source_on_the_right_is_in_the_right_ear() {
        let source = Source {
            name: "x".into(),
            at: Some([5.0, 0.0]),
            away: 5.0,
            reach: 10.0,
            clip: Clip {
                samples: vec![0.5; 22_050],
                rate: 22_050,
                secs: 1.0,
            },
            clock: SoundClock::looping(3, 0.0, 1.0).unwrap(),
            bake_ms: 0,
        };
        let mut mix = vec![[0.0; 2]; 44_100];
        add(&source, 1.75e9, &mut mix);
        assert!(
            mix.iter()
                .all(|s| s[0].abs() < 1e-3 && (s[1] - 0.5).abs() < 1e-3)
        );
    }
}
