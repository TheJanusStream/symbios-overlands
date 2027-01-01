//! What holds for every voice, and the pitch of the main ones against the
//! recordings they were measured on.

use symbios_avatar::animal::species;

use super::*;

const SAYS: [Say; 4] = [Say::Idle, Say::Alarm, Say::Hello, Say::Pleased];

/// Every take there is, of everybody.
fn takes() -> impl Iterator<Item = (&'static str, Say, u8, Vec<f32>)> {
    let names = species::ALL.iter().map(|s| s.name).chain([PEOPLE]);
    names
        .flat_map(|who| SAYS.map(|say| (who, say)))
        .filter_map(|(who, say)| Some((who, say, manner(who, say)?.takes)))
        .flat_map(|(who, say, many)| (0..many).map(move |take| (who, say, take)))
        .map(|(who, say, take)| (who, say, take, call(who, say, take).expect("a take")))
}

/// Mean power of the loudest fifth of a second, in dB.
fn loudness(samples: &[f32]) -> f32 {
    let power = |part: &[f32]| part.iter().map(|s| s * s).sum::<f32>() / 4_800.0;
    let parts = (0..samples.len()).step_by(1_200);
    let loudest = parts
        .map(|at| power(&samples[at..samples.len().min(at + 4_800)]))
        .fold(1e-9, f32::max);
    10.0 * loudest.log10()
}

/// The pitch where the call is loudest, by how well it repeats itself.
fn pitch(samples: &[f32], low: f32, high: f32) -> f32 {
    let long = (3.0 * RATE as f32 / low) as usize;
    let at = (0..samples.len().saturating_sub(2 * long))
        .step_by(480)
        .max_by(|&a, &b| {
            let power = |i: usize| samples[i..i + long].iter().map(|s| s * s).sum::<f32>();
            power(a).total_cmp(&power(b))
        })
        .unwrap_or(0);
    let from = &samples[at..at + long];
    let alike = |lag: usize| {
        let to = &samples[at + lag..at + lag + long];
        let both = from.iter().zip(to).map(|(a, b)| a * b).sum::<f32>();
        both / to.iter().map(|s| s * s).sum::<f32>().max(1e-9).sqrt()
    };
    let lags = (RATE as f32 / high) as usize..=(RATE as f32 / low) as usize;
    let most = lags.clone().map(alike).fold(0.0, f32::max);
    // Two rounds are as alike as one: the shortest that will do.
    let near = lags.clone().find(|&lag| alike(lag) > 0.85 * most);
    let near = near.unwrap_or(1);
    let best = (near..near + near / 8 + 2).max_by(|&a, &b| alike(a).total_cmp(&alike(b)));
    RATE as f32 / best.unwrap_or(1) as f32
}

#[test]
fn every_kind_has_a_voice_or_is_known_to_be_silent() {
    for kind in &species::ALL {
        let heard =
            manner(kind.name, Say::Idle).is_some() || manner(kind.name, Say::Alarm).is_some();
        assert_ne!(heard, cast::is_known_silent(kind.name), "{}", kind.name);
    }
    assert!(manner(PEOPLE, Say::Idle).is_some());
    assert!(manner("a thing nobody knows", Say::Idle).is_none());
    assert!(call("a thing nobody knows", Say::Alarm, 0).is_none());
}

#[test]
fn a_manner_says_when_it_is_heard() {
    for kind in &species::ALL {
        for say in SAYS {
            let Some(how) = manner(kind.name, say) else {
                continue;
            };
            assert!(
                how.reach >= 1.0 && how.reach <= 40.0,
                "{} {say:?}",
                kind.name
            );
            assert!(how.loud > 0.0 && how.loud <= 1.0, "{} {say:?}", kind.name);
            assert!((0.0..=1.0).contains(&how.answers), "{} {say:?}", kind.name);
            assert!(how.takes > 0, "{} {say:?}", kind.name);
            assert!(
                say == Say::Idle || how.every == 0.0,
                "{} {say:?}",
                kind.name
            );
        }
    }
}

#[test]
fn no_take_is_empty_clips_or_clicks() {
    for (who, say, take, samples) in takes() {
        let name = format!("{who} {say:?} {take}");
        let long = samples.len() as f32 / RATE as f32;
        assert!(long > 0.03 && long <= 8.0, "{name}: {long} s");
        assert!(samples.iter().all(|s| s.is_finite()), "{name}");
        let top = samples.iter().fold(0.0f32, |top, s| top.max(s.abs()));
        assert!((top - 0.9).abs() < 0.01, "{name}: {top}");
        let edge = samples[0].abs().max(samples[samples.len() - 1].abs());
        assert!(edge < 0.02, "{name}: {edge}");
    }
}

#[test]
fn the_takes_of_one_call_are_as_loud_as_each_other() {
    let mut seen: Vec<((&str, Say), f32, f32)> = Vec::new();
    for (who, say, _, samples) in takes() {
        let loud = loudness(&samples);
        match seen.iter_mut().find(|s| s.0 == (who, say)) {
            Some((_, low, high)) => (*low, *high) = (low.min(loud), high.max(loud)),
            None => seen.push(((who, say), loud, loud)),
        }
    }
    for ((who, say), low, high) in seen {
        assert!(high - low < 3.0, "{who} {say:?}: {low} to {high} dB");
    }
}

#[test]
fn the_same_arguments_give_the_same_samples_and_another_take_gives_others() {
    for who in ["sheep", "raven", "honeybee", PEOPLE] {
        let first = call(who, Say::Idle, 1);
        assert_eq!(first, call(who, Say::Idle, 1), "{who}");
        assert_ne!(first, call(who, Say::Idle, 2), "{who}");
    }
}

#[test]
fn the_main_kinds_speak_at_the_pitch_that_was_measured() {
    // Hz, a little wider than the recordings: two animals differ too.
    for (who, say, low, high) in [
        ("retriever", Say::Hello, 400.0, 720.0),
        ("house cat", Say::Idle, 420.0, 620.0),
        ("house cat", Say::Pleased, 22.0, 34.0),
        ("sheep", Say::Idle, 180.0, 260.0),
        ("goat", Say::Idle, 220.0, 310.0),
        ("cow", Say::Idle, 70.0, 175.0),
        ("horse", Say::Idle, 1_300.0, 2_500.0),
        ("rooster", Say::Idle, 640.0, 980.0),
        ("wolf", Say::Idle, 320.0, 680.0),
    ] {
        for take in 0..3 {
            let samples = call(who, say, take).expect("a voice");
            let hz = pitch(&samples, low * 0.6, high * 1.4);
            assert!((low..=high).contains(&hz), "{who} {say:?} {take}: {hz} Hz");
        }
    }
}

#[test]
fn the_speakers_go_from_deep_to_high_and_the_first_lines_are_short() {
    let at = |speaker| pitch(&murmur(speaker, 4).expect("a line"), 65.0, 420.0);
    assert!(at(0) < 110.0 && at(SPEAKERS - 1) > 200.0);
    for speaker in 0..SPEAKERS {
        for line in 0..LINES {
            let long = murmur(speaker, line).expect("a line").len() as f32 / RATE as f32;
            let asked = if line < 4 { 0.8..=2.3 } else { 1.9..=4.6 };
            assert!(asked.contains(&long), "{speaker} {line}: {long} s");
        }
        assert!(hello(speaker).is_some());
    }
    assert!(murmur(SPEAKERS, 0).is_none() && murmur(0, LINES).is_none());
    assert!(hello(SPEAKERS).is_none());
}
