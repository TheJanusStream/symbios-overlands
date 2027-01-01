//! What those who live here say (#2173), and when.
//!
//! The sounds are [`gen_jobs::voice`]'s: a throat for every kind, baked off the frame's
//! thread the first time somebody near says something. Here is who says what, and when.
//! What one hears of them when nothing is the matter follows from the piece and the
//! clock, as their day does ([`super::round`]), so two visitors hear the same sheep at
//! the same moment and nothing is sent; what they say because somebody came near, each
//! visitor's machine has them say.
//!
//! A sound hangs on the body that makes it and goes with it, and the mouth opens as far
//! as the sound is loud ([`Says`]).

use std::sync::Arc;

use bevy::audio::{AudioPlayer, AudioSource, PlaybackMode, PlaybackSettings, SpatialScale, Volume};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::tasks::futures_lite::future;
use bevy::tasks::{Task, block_on};
use gen_jobs::Line;
use gen_jobs::voice::{self, Manner, Say, When};
use symbios_avatar::Rig;
use symbios_avatar::anim::{Clip, Key, Pose, Target, Track};
use symbios_avatar::plan::Zone;

use super::round::{Act, draw, share};
use super::{Dweller, Living};
use crate::drawn_environment::DrawnEnvironment;
use crate::offload::{GenJob, GenResult, offload};
use crate::sound_clock::Pcm16;
use crate::world_builder::spin::SpinClock;

/// How loud the loudest of them is beside one, against a sound at full volume.
const LOUDEST: f32 = 0.75;

/// Quieter than this at the listener, nobody is heard over the wind and nothing is baked:
/// from some six times as far off as they reach.
const HEARD: f32 = 0.02;

/// How many of them sound at once.
const AT_ONCE: usize = if cfg!(target_arch = "wasm32") { 6 } else { 10 };

/// How many clips are kept, the last ones used.
const KEPT: usize = if cfg!(target_arch = "wasm32") {
    48
} else {
    128
};

/// How long before it is due a clip is baked (s), and how late it may still sound.
const AHEAD: f64 = 1.6;
const LATE: f64 = 0.9;

/// How many times a second the mouth is told how far to open.
const MOUTHS: f32 = 30.0;

/// How long the lines are that two people talk in, one after the other (s).
const LINE: f64 = 4.4;

/// How many of one herd cry out at once, and how long until the next may (s).
const CRIES: u32 = 3;
const CRY: f64 = 0.28;
const CALM: f64 = 5.0;

/// What somebody is saying, for their mouth.
#[derive(Clone, Debug)]
pub(super) struct Says {
    /// How far it is open, [`MOUTHS`] times a second.
    open: Arc<[u8]>,
    /// How far along they are (s), and how fast they go through it.
    at: f32,
    speed: f32,
}

impl Says {
    /// How far the mouth is open `dt` seconds on, nought to one; nothing once they have
    /// said it.
    pub(super) fn go_on(&mut self, dt: f32) -> Option<f32> {
        self.at += dt * self.speed;
        let at = self.at * MOUTHS;
        let of = |k: usize| Some(f32::from(*self.open.get(k)?) / 255.0);
        let (now, next) = (of(at as usize)?, of(at as usize + 1).unwrap_or(0.0));
        Some(now + (next - now) * at.fract())
    }
}

/// Opens the mouth of `rig` by `open` of the way: a jaw, a beak, a person's chin.
pub(super) fn open_mouth(rig: &Rig, pose: &mut Pose, open: f32) {
    if open < 0.01 {
        return;
    }
    if rig.build.is_some() {
        // A person's is a chin on two facial joints, the first of which turns.
        let facial =
            |joint: usize| rig.joints[joint].marker && rig.joints[joint].zone == Zone::Head;
        let pivot = (0..rig.len())
            .filter(|&tip| facial(tip))
            .find_map(|tip| rig.joints[tip].parent.filter(|&pivot| facial(pivot)));
        if let Some(pivot) = pivot {
            pose.rotations[pivot] *= Quat::from_rotation_x(open * TALKS);
        }
        return;
    }
    let key = |time: f32| Key::new(time, Vec3::Y * open);
    Clip::new([Track::new(Target::Jaw, [key(0.0), key(1.0)])]).apply(rig, pose, 0.5);
}

/// How far a person's chin turns for the loudest of a sentence (radians).
const TALKS: f32 = 0.2;

/// A baked line.
#[derive(Clone)]
struct Spoken {
    sound: Handle<AudioSource>,
    open: Arc<[u8]>,
}

enum Slot {
    Baking(Task<GenResult>),
    Ready(Spoken),
    /// There is nothing to hear.
    Silent,
}

/// Every line that was said of late.
#[derive(Resource, Default)]
pub(super) struct Voices {
    lines: HashMap<Line, (Slot, u64)>,
    /// Counts up with every line asked for: which was used last.
    used: u64,
}

impl Voices {
    /// `line`, if it is there; asks for it if nobody has.
    fn get(&mut self, line: &Line) -> Option<Spoken> {
        self.used += 1;
        let used = self.used;
        if let Some((slot, last)) = self.lines.get_mut(line) {
            *last = used;
            return match slot {
                Slot::Ready(spoken) => Some(spoken.clone()),
                Slot::Baking(_) | Slot::Silent => None,
            };
        }
        let task = offload(GenJob::Voice(line.clone()));
        self.lines.insert(line.clone(), (Slot::Baking(task), used));
        None
    }

    /// Takes in what was baked, and forgets what was not said for longest.
    fn land(&mut self, sounds: &mut Assets<AudioSource>) {
        for (slot, _) in self.lines.values_mut() {
            let Slot::Baking(task) = slot else { continue };
            let Some(result) = block_on(future::poll_once(task)) else {
                continue;
            };
            *slot = match result {
                GenResult::Audio(bytes) if !bytes.is_empty() => Slot::Ready(Spoken {
                    open: mouth_of(&bytes).into(),
                    sound: sounds.add(AudioSource {
                        bytes: bytes.into(),
                    }),
                }),
                _ => Slot::Silent,
            };
        }
        while self.lines.len() > KEPT {
            let oldest = self
                .lines
                .iter()
                .filter(|(_, (slot, _))| !matches!(slot, Slot::Baking(_)))
                .min_by_key(|(_, (_, used))| *used)
                .map(|(line, _)| line.clone());
            let Some(oldest) = oldest else { break };
            self.lines.remove(&oldest);
        }
    }
}

/// How far a mouth is open all along the clip `wav`, out of 255.
fn mouth_of(wav: &[u8]) -> Vec<u8> {
    let Some(clip) = Pcm16::of(wav) else {
        return Vec::new();
    };
    let step = (clip.rate as f32 / MOUTHS) as usize;
    let loud: Vec<f32> = clip
        .mono(wav)
        .chunks(step.max(1))
        .map(|part| (part.iter().map(|s| s * s).sum::<f32>() / part.len() as f32).sqrt())
        .collect();
    let most = loud.iter().copied().fold(1e-4, f32::max);
    loud.iter()
        .map(|loud| ((loud / most).sqrt() * 255.0) as u8)
        .collect()
}

/// A call somebody makes of themselves.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Due {
    at: f64,
    member: usize,
    take: u8,
}

/// The calls of `count` of them whose piece draws `seed`, from after `from` until `to`:
/// each at its own moment, now and then one that is answered.
fn calls(seed: u64, count: usize, manner: &Manner, from: f64, to: f64) -> Vec<Due> {
    if manner.every <= 0.0 || count == 0 || to <= from {
        return Vec::new();
    }
    // Twelve sheep say more than one does, and not twelve times as much.
    let long = f64::from((manner.every / (count as f32).powf(0.65)).max(1.5));
    let takes = u64::from(manner.takes.max(1));
    let answer = 3.2;
    let (first, last) = (((from - answer) / long).floor(), (to / long).floor());
    let mut all = Vec::new();
    for k in first as i64..=last as i64 {
        let of = |what: u64| share(seed, [30, k as u64, what]);
        let whole = |what: u64| draw(seed, [31, k as u64, what]);
        if of(0) > 0.85 {
            continue;
        }
        let at = (k as f64 + f64::from(of(1))) * long;
        let member = (whole(0) % count as u64) as usize;
        all.push(Due {
            at,
            member,
            take: (whole(1) % takes) as u8,
        });
        if count > 1 && of(2) < manner.answers {
            let by = 1 + (whole(2) % (count as u64 - 1)) as usize;
            all.push(Due {
                at: at + 0.9 + 2.0 * f64::from(of(3)),
                member: (member + by) % count,
                take: (whole(3) % takes) as u8,
            });
        }
    }
    all.retain(|due| due.at > from && due.at <= to);
    all
}

/// Who of a pair that talks says which line, from after `from` until `to`.
fn lines(seed: u64, pair: usize, from: f64, to: f64) -> Vec<Due> {
    let own = f64::from(share(seed, [32, pair as u64, 0])) * LINE;
    let (first, last) = (
        ((from + own) / LINE).floor() - 1.0,
        ((to + own) / LINE).floor(),
    );
    let mut all = Vec::new();
    for k in first as i64..=last as i64 {
        let of = |what: u64| share(seed, [33 + pair as u64, k as u64, what]);
        // A pause now and then, and now and then one goes on.
        if of(0) < 0.16 {
            continue;
        }
        let goes_on = u64::from(of(1) < 0.2);
        all.push(Due {
            at: k as f64 * LINE - own + 0.7 * f64::from(of(2)),
            member: 2 * pair + ((k as u64 + goes_on) % 2) as usize,
            take: (draw(seed, [34 + pair as u64, k as u64, 3]) % u64::from(voice::LINES)) as u8,
        });
    }
    all.retain(|due| due.at > from && due.at <= to);
    all
}

/// The voice of somebody whose body is as feminine as `build` says, from a man's at -1
/// to a woman's at 1, and who draws `own`.
pub(super) fn speaker_of(build: f32, own: f32) -> u8 {
    let last = f32::from(voice::SPEAKERS - 1);
    let middle = 0.5 + 0.34 * build.clamp(-1.0, 1.0);
    ((middle + 0.3 * (own - 0.5)).clamp(0.0, 1.0) * last).round() as u8
}

/// Something that is to be heard as soon as it is baked.
struct Waits {
    who: Entity,
    line: Line,
    manner: Manner,
    /// On the game's own clock, after which it is too late.
    until: f64,
    speed: f32,
}

/// What [`speak`] remembers from one frame to the next.
#[derive(Default)]
pub(super) struct Said {
    /// The clock up to which everybody has said what they had to.
    until: Option<f64>,
    waits: Vec<Waits>,
    /// When one of a home cried out last, and how many since it was quiet.
    cries: HashMap<Entity, (f64, u32)>,
}

/// From where they are heard: the camera, as every sound, and the body it follows. The
/// camera hangs some twelve metres behind that, and who purrs at the body's feet would
/// not be heard there.
#[derive(Clone, Copy, Debug)]
struct Ears {
    lens: Vec3,
    body: Option<Vec3>,
}

impl Ears {
    /// How far the camera may be from the body it follows (m); farther off it follows
    /// nobody.
    const FOLLOWS: f32 = 40.0;

    fn new(lens: Vec3, body: Option<Vec3>) -> Self {
        let body = body.filter(|body| body.distance(lens) < Self::FOLLOWS);
        Self { lens, body }
    }

    /// How far off somebody at `place` is heard.
    fn far(&self, place: Vec3) -> f32 {
        let body = self.body.map_or(f32::MAX, |body| body.distance(place));
        self.lens.distance(place).min(body)
    }

    /// The reach a sound of `reach` has to have at the camera, so that it is as loud there
    /// as it is where it is heard.
    fn reach(&self, reach: f32, place: Vec3) -> f32 {
        reach.max(0.1) * (self.lens.distance(place) / self.far(place).max(0.5)).max(1.0)
    }
}

/// A sound that one of them makes, and when it has ended, on the game's own clock: where
/// nothing plays it, on a machine without loudspeakers, nothing else takes it away.
#[derive(Component)]
pub(super) struct Sounds(f64);

/// Has everybody say what it is time for, and what has just happened to them.
#[allow(clippy::too_many_arguments)]
pub(super) fn speak(
    mut commands: Commands,
    time: Res<Time>,
    real: Res<Time<Real>>,
    living: Res<Living>,
    clock: Option<ResMut<SpinClock>>,
    drawn: Option<Res<DrawnEnvironment>>,
    muted: Option<Res<crate::audio_mute::AudioMuted>>,
    sounds: Option<ResMut<Assets<AudioSource>>>,
    mut voices: ResMut<Voices>,
    mut said: Local<Said>,
    ears: Query<&GlobalTransform, With<bevy::audio::SpatialListener>>,
    player: Query<&GlobalTransform, With<crate::state::LocalPlayer>>,
    making: Query<(Entity, &Sounds)>,
    mut dwellers: Query<(Entity, &mut Dweller)>,
) {
    let (Some(mut clock), Some(mut sounds)) = (clock, sounds) else {
        return;
    };
    let now = clock.now(&time, &real) + living.moment;
    let was = said
        .until
        .replace(now)
        .filter(|was| (0.0..2.0).contains(&(now - was)));
    let passed = time.elapsed_secs_f64();
    for (sound, _) in making.iter().filter(|(_, ends)| ends.0 < passed) {
        commands.entity(sound).try_despawn();
    }
    let silent = muted.is_some_and(|muted| muted.0);
    let (Some(was), Ok(ear), false) = (was, ears.single(), silent || dwellers.is_empty()) else {
        said.waits.clear();
        for (_, mut dweller) in &mut dwellers {
            dweller.bypass_change_detection().news = None;
        }
        return;
    };
    voices.land(&mut sounds);
    let body = player.single().map(GlobalTransform::translation).ok();
    let ears = Ears::new(ear.translation(), body);
    let dark = drawn.is_some_and(|drawn| drawn.lights() > super::DARK);
    let heard = |dweller: &Dweller, manner: &Manner| {
        let far = ears.far(dweller.stands()) / manner.reach.max(0.1);
        manner.loud / (far * far).max(1.0) > HEARD
    };
    let Said { waits, cries, .. } = &mut *said;
    // Also where the clock was set back.
    cries.retain(|_, (last, _)| (0.0..CALM).contains(&(now - *last)));
    let late = passed + LATE;

    // What has just happened to them.
    let mut pairs = HashMap::<(Entity, usize), u32>::default();
    let mut homes = HashMap::<Entity, (u64, Arc<str>, usize)>::default();
    for (entity, mut dweller) in &mut dwellers {
        let dweller = dweller.bypass_change_detection();
        let home = homes
            .entry(dweller.of)
            .or_insert_with(|| (dweller.seed, dweller.who.clone(), 0));
        home.2 = home.2.max(dweller.member + 1);
        if dweller.talks {
            *pairs.entry((dweller.of, dweller.member / 2)).or_default() += 1;
        }
        let Some(say) = dweller.news.take() else {
            continue;
        };
        let Some(manner) = voice::manner(&dweller.who, say).filter(|manner| heard(dweller, manner))
        else {
            continue;
        };
        if say == Say::Alarm {
            let (last, many) = cries.entry(dweller.of).or_insert((f64::MIN, 0));
            if *many >= CRIES || now - *last < CRY {
                continue;
            }
            (*last, *many) = (now, *many + 1);
        }
        let own = draw(dweller.seed, [35, dweller.member as u64, now as u64]);
        let line = line_of(dweller, say, (own % u64::from(manner.takes.max(1))) as u8);
        waits.push(Waits {
            who: entity,
            line,
            manner,
            until: late,
            speed: pitch_of(dweller),
        });
    }

    // What is due by the clock: asked for a little ahead, and said when it is time.
    let mut due = Vec::new();
    for (&home, (seed, who, count)) in &homes {
        if &**who == crate::pds::life::PEOPLE {
            continue;
        }
        let Some(manner) = voice::manner(who, Say::Idle) else {
            continue;
        };
        let time = match manner.when {
            When::Day => !dark,
            When::Night => dark,
            When::Always => true,
        };
        if time {
            due.extend(
                calls(*seed, *count, &manner, was, now + AHEAD)
                    .into_iter()
                    .map(|due| (home, manner, due)),
            );
        }
    }
    if let Some(manner) = voice::manner(crate::pds::life::PEOPLE, Say::Idle) {
        for (&(home, pair), _) in pairs.iter().filter(|(_, both)| **both == 2) {
            let seed = homes[&home].0;
            due.extend(
                lines(seed, pair, was, now + AHEAD)
                    .into_iter()
                    .map(|due| (home, manner, due)),
            );
        }
    }
    for (home, manner, due) in due {
        let Some((entity, dweller)) = dwellers
            .iter()
            .find(|(_, dweller)| dweller.of == home && dweller.member == due.member)
        else {
            continue;
        };
        let act = dweller.turn.as_ref().map(|turn| turn.act);
        let sleeps = act == Some(Act::Sleep) && manner.when != When::Night;
        if sleeps || act == Some(Act::Away) || !heard(dweller, &manner) {
            continue;
        }
        let line = line_of(dweller, Say::Idle, due.take);
        if due.at > now {
            voices.get(&line);
        } else {
            waits.push(Waits {
                who: entity,
                line,
                manner,
                until: late,
                speed: pitch_of(dweller),
            });
        }
    }

    let mut left = AT_ONCE.saturating_sub(making.iter().len());
    waits.retain(|wait| {
        let Ok((_, mut dweller)) = dwellers.get_mut(wait.who) else {
            return false;
        };
        // Nobody says two things at once.
        if passed > wait.until || left == 0 || dweller.says.is_some() {
            return false;
        }
        let Some(spoken) = voices.get(&wait.line) else {
            return true;
        };
        left -= 1;
        let long = spoken.open.len() as f32 / MOUTHS / wait.speed.max(0.1);
        let dweller = dweller.bypass_change_detection();
        let reach = ears.reach(wait.manner.reach, dweller.stands());
        dweller.says = Some(Says {
            open: spoken.open,
            at: 0.0,
            speed: wait.speed,
        });
        commands.spawn((
            Sounds(passed + f64::from(long) + 2.0),
            ChildOf(wait.who),
            // About where the mouth is, in the body's own size.
            Transform::from_translation(Vec3::Y * 0.9 * dweller.tall / dweller.scale),
            AudioPlayer::new(spoken.sound),
            PlaybackSettings {
                mode: PlaybackMode::Despawn,
                spatial: true,
                spatial_scale: Some(SpatialScale::new(1.0 / reach)),
                volume: Volume::Linear(LOUDEST * wait.manner.loud.clamp(0.0, 1.0)),
                speed: wait.speed,
                ..PlaybackSettings::ONCE
            },
        ));
        false
    });
}

/// What `dweller` says when they say `say`, in its take `take`.
fn line_of(dweller: &Dweller, say: Say, take: u8) -> Line {
    let call = |take: u8| Line::Call {
        who: dweller.who.to_string(),
        say,
        take,
    };
    if &*dweller.who != crate::pds::life::PEOPLE {
        return call(take);
    }
    let speaker = dweller.speaker;
    match say {
        Say::Idle => Line::Murmur {
            speaker,
            line: take % voice::LINES,
        },
        Say::Hello => Line::Hello { speaker },
        // A take of people's is whose voice it is.
        Say::Alarm | Say::Pleased => call(speaker),
    }
}

/// How much higher the voice of `dweller` is than that of their kind: no two are the
/// same, and a young one's is a young one's.
fn pitch_of(dweller: &Dweller) -> f32 {
    let own = 0.94 + 0.12 * share(dweller.seed, [36, dweller.member as u64, 0]);
    let size = dweller.scale / dweller.home.scale;
    own * size.clamp(0.3, 1.5).powf(-0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHEEP: Manner = Manner {
        reach: 6.0,
        loud: 0.5,
        every: 40.0,
        answers: 0.5,
        when: When::Day,
        takes: 4,
    };

    /// A dog at the visitor's feet is as loud at the camera behind them as it is there,
    /// and one by the camera as loud as it is; a camera that has flown off hears by itself.
    #[test]
    fn whoever_is_at_ones_feet_is_heard() {
        let lens = Vec3::new(0.0, 5.0, 12.0);
        let loud = |ears: Ears, place: Vec3| {
            let scaled = lens.distance(place) / ears.reach(3.0, place);
            (1.0 / (scaled * scaled)).min(1.0)
        };
        let ears = Ears::new(lens, Some(Vec3::ZERO));
        assert!(loud(ears, Vec3::X) > 0.99);
        let far = Vec3::new(0.0, 0.0, -6.0);
        assert!((loud(ears, far) - 0.25).abs() < 0.01, "{}", loud(ears, far));
        assert!(loud(ears, lens + Vec3::X) > 0.99);
        let alone = Ears::new(lens, Some(Vec3::X * 300.0));
        assert!(loud(alone, Vec3::X) < 0.06 && alone.far(Vec3::X * 300.0) > 290.0);
    }

    /// Whoever listens from another moment on, in other frames, hears the same calls;
    /// and twelve call more often than one, but not twelve times as often.
    #[test]
    fn two_visitors_hear_the_same_sheep() {
        let all = calls(7, 12, &SHEEP, 1000.0, 1600.0);
        let mut parts = Vec::new();
        let mut at = 1000.0;
        while at < 1600.0 {
            let next = (at + 0.37_f64).min(1600.0);
            parts.extend(calls(7, 12, &SHEEP, at, next));
            at = next;
        }
        let sorted = |mut all: Vec<Due>| {
            all.sort_by(|a, b| a.at.total_cmp(&b.at));
            all
        };
        let (all, parts) = (sorted(all), sorted(parts));
        assert_eq!(all, parts);
        assert!(all.iter().all(|due| due.member < 12 && due.take < 4));
        let alone = calls(7, 1, &SHEEP, 1000.0, 1600.0).len();
        assert!((6..=16).contains(&alone), "{alone}");
        assert!(
            (3 * alone..9 * alone).contains(&all.len()),
            "{alone} and {}",
            all.len()
        );
    }

    /// Two who talk take turns, and neither is talked over.
    #[test]
    fn two_who_talk_take_turns() {
        let all = lines(3, 1, 500.0, 900.0);
        assert!(all.iter().all(|due| due.member == 2 || due.member == 3));
        let first = all.iter().filter(|due| due.member == 2).count();
        assert!(first * 4 > all.len() && first * 4 < 3 * all.len());
        for two in all.windows(2) {
            assert!(two[1].at - two[0].at > LINE - 0.75, "{two:?}");
        }
    }

    /// A mouth opens with the sound and is shut in its pauses.
    #[test]
    fn a_mouth_opens_with_the_sound() {
        let rate = voice::RATE as usize;
        let samples: Vec<f32> = (0..rate)
            .map(|at| {
                let loud = if at < rate / 2 { 0.0 } else { 0.8 };
                loud * (at as f32 * 0.2).sin()
            })
            .collect();
        let wav = bevy_symbios_audio::samples_to_wav_bytes_pcm16(&samples, voice::RATE);
        let open = mouth_of(&wav);
        assert_eq!(open.len(), 30);
        assert!(open[..14].iter().all(|open| *open == 0));
        assert!(open[16..].iter().all(|open| *open > 200), "{open:?}");
        let mut says = Says {
            open: open.into(),
            at: 0.0,
            speed: 1.0,
        };
        assert!(says.go_on(0.2).is_some_and(|open| open < 0.01));
        assert!(says.go_on(0.5).is_some_and(|open| open > 0.8));
        assert!(says.go_on(0.5).is_none());
    }

    /// A man's voice is deeper than a woman's, whatever they draw.
    #[test]
    fn a_voice_goes_with_the_body() {
        for own in [0.0, 0.3, 0.99] {
            assert!(speaker_of(-1.0, own) < speaker_of(1.0, own));
        }
        assert!(speaker_of(1.0, 1.0) < voice::SPEAKERS);
    }

    /// Every body that says something has a mouth to open for it.
    #[test]
    fn everybody_opens_their_mouth() {
        for who in ["sheep", "raven", "retriever", crate::pds::life::PEOPLE] {
            let params = crate::pds::life::InhabitantsParams {
                who: who.into(),
                count: 1,
                seed: 7,
                ..Default::default()
            };
            let record = crate::life::looks(&params, 1).remove(0);
            let rig = symbios_avatar::Avatar::build(&record).expect("a body").rig;
            let shut = Pose::rest(&rig);
            let mut open = shut.clone();
            open_mouth(&rig, &mut open, 1.0);
            let moved = shut
                .rotations
                .iter()
                .zip(&open.rotations)
                .any(|(a, b)| a.angle_between(*b) > 0.1);
            assert!(moved, "{who}");
        }
    }
}
