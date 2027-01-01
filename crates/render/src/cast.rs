//! `--cast` (#2059): further named bodies in a world's picture, each in a
//! place of its own.
//!
//! `--walker-avatar` names one body, and everybody else in its picture is
//! rolled from a seed and walks beside it. A scene between two of the agents
//! needs both by name and one of them standing: the lead comes down the lane,
//! the other waits at the gate and greets. A member of the cast is a body on
//! foot from a file or a recipe, put down at a place, looking along a compass
//! bearing, walking or not, with gestures at given seconds. It stands beside a
//! `--walker`, a `--driver` or nobody; without a walker the first of the cast
//! is the body `--focus walker` follows.
//!
//! A member can also do something to those who live in the world (#2173), as a
//! visitor does with a key: `deed=stroke@2`.

use std::sync::Mutex;

use bevy::prelude::*;
use bevy_symbios_avatar::{AvatarDriver, Drive};

use super::headless::{ClipTiming, Clock};
use super::rigged::{self, RiggedBuilt};
use super::world::{Dressed, Walker, Way, spawn_one_walker};
use crate::life::deeds::{self, Company, Deed, Did, Offer};
use crate::player::RiggedRoot;
use crate::player::emote::EmoteRequest;
use crate::terrain::FinishedHeightMap;

/// Seconds a member has been walking when the first frame is shot, so that it
/// is mid-stride there as a `--walker` is.
const MID_STRIDE: f32 = 1.5;

/// One `--cast`: who, where, and what they do.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Member {
    /// A file or a recipe, as `--driver` takes them.
    pub(super) who: String,
    /// Where it is on the first frame, `x,z`.
    at: Vec2,
    /// About how high what it stands on is (`x,y,z`), where that is more than
    /// a step over the land: a bridge, an upper floor, a path over water.
    over: Option<f32>,
    /// The compass bearing it looks along, degrees: north (-Z) 0, east 90.
    bearing: f32,
    /// Its pace along that bearing (m/s); 0 stands.
    pace: f32,
    /// Seconds into the clip at which it stops walking.
    stops: Option<f32>,
    /// What it does, and at which second of the clip.
    cues: Vec<(f32, Cue)>,
}

/// One thing a member does.
#[derive(Clone, Debug, PartialEq)]
enum Cue {
    /// A gesture of its body, by the name the engine has for it.
    Gesture(String),
    /// A deed to whoever lives there and is before it.
    Deed(Deed),
}

impl Member {
    /// `WHO x,z>BEARING [walk=PACE] [for=SECONDS] [do=GESTURE@SECOND]...
    /// [deed=wave|stroke|feed@SECOND]...`, a gesture's spaces as `_`, and the
    /// place `x,y,z` for a body on something high over the land.
    pub(super) fn read(said: &str) -> Result<Self, String> {
        let mut words = said.split_whitespace();
        let who = words.next().ok_or("nobody named")?.to_owned();
        let place = words
            .next()
            .ok_or_else(|| format!("{who}: no place - WHO x,z>BEARING"))?;
        let (at, bearing) = place.split_once('>').unwrap_or((place, "0"));
        let numbers: Option<Vec<f32>> = at.split(',').map(number).collect();
        let (at, over) = match numbers.as_deref() {
            Some(&[x, z]) => (Vec2::new(x, z), None),
            Some(&[x, y, z]) => (Vec2::new(x, z), Some(y)),
            _ => return Err(format!("{place:?}: not a place, x,z>BEARING")),
        };
        let bearing =
            number(bearing).ok_or_else(|| format!("{place:?}: {bearing:?} is no bearing"))?;
        let mut member = Self {
            who,
            at,
            over,
            bearing,
            pace: 0.0,
            stops: None,
            cues: Vec::new(),
        };
        for word in words {
            let bad = || {
                format!(
                    "{word:?}: not walk=PACE, for=SECONDS, do=GESTURE@SECOND or \
                     deed=wave|stroke|feed@SECOND"
                )
            };
            match word.split_once('=').ok_or_else(bad)? {
                ("walk", pace) => {
                    member.pace = number(pace).filter(|p| *p >= 0.0).ok_or_else(bad)?
                }
                ("for", secs) => {
                    member.stops = Some(number(secs).filter(|s| *s >= 0.0).ok_or_else(bad)?);
                }
                ("do", cue) => {
                    let (gesture, second) = cue.split_once('@').unwrap_or((cue, "0"));
                    let second = number(second).ok_or_else(bad)?;
                    if gesture.is_empty() {
                        return Err(bad());
                    }
                    let gesture = gesture.replace('_', " ");
                    member.cues.push((second, Cue::Gesture(gesture)));
                }
                ("deed", cue) => {
                    let (deed, second) = cue.split_once('@').unwrap_or((cue, "0"));
                    let second = number(second).ok_or_else(bad)?;
                    let deed = [Deed::Wave, Deed::Stroke, Deed::Feed]
                        .into_iter()
                        .find(|known| known.word() == deed)
                        .ok_or_else(bad)?;
                    member.cues.push((second, Cue::Deed(deed)));
                }
                _ => return Err(bad()),
            }
        }
        Ok(member)
    }

    /// The way it looks and walks, on the ground plane.
    fn dir(&self) -> Vec2 {
        let bearing = self.bearing.to_radians();
        Vec2::new(bearing.sin(), -bearing.cos())
    }
}

/// `word` as a finite number.
fn number(word: &str) -> Option<f32> {
    word.parse().ok().filter(|n: &f32| n.is_finite())
}

/// The cast, built before the app stood up; taken once.
#[derive(Resource)]
pub(super) struct Cast(Mutex<Vec<(Member, RiggedBuilt)>>);

/// Everybody `said` names, read and built, or what is wrong and exit.
pub(super) fn build_or_exit(said: &[String]) -> Option<Cast> {
    if said.is_empty() {
        return None;
    }
    let cast = said
        .iter()
        .map(|said| {
            let member = Member::read(said).unwrap_or_else(|e| refuse(said, &e));
            let avatar =
                super::driver::read_driver(&member.who).unwrap_or_else(|e| refuse(said, &e));
            if avatar.record.body.rigged_ref().is_none() {
                refuse(said, "not a body on foot");
            }
            let built = rigged::build_or_exit("--cast", &member.who, &avatar);
            (member, built)
        })
        .collect();
    Some(Cast(Mutex::new(cast)))
}

fn refuse(said: &str, why: &str) -> ! {
    eprintln!("--cast {said:?}: {why}");
    std::process::exit(2);
}

/// What a member still has to do, soonest first.
#[derive(Component)]
pub(super) struct Cues(Vec<(f32, Cue)>);

/// Put the cast in its places, once the world has settled as for the walkers
/// (`super::world::spawn_walker`).
#[allow(clippy::too_many_arguments)]
pub(super) fn spawn(
    mut commands: Commands,
    cast: Res<Cast>,
    walkers: Option<Res<super::world::WalkerSpec>>,
    timing: Res<ClipTiming>,
    heightmap: Res<FinishedHeightMap>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut bindposes: ResMut<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>,
) {
    let members = cast.0.lock().map(|mut cast| std::mem::take(&mut *cast));
    for (i, (member, built)) in members.unwrap_or_default().into_iter().enumerate() {
        let dir = member.dir();
        let chassis = spawn_one_walker(
            &mut commands,
            &heightmap,
            Dressed {
                name: format!("--cast {}", member.who),
                idle_seed: built.idle_seed,
                avatar: built.avatar,
                worn: built.worn,
            },
            &Way {
                from: member.at - dir * member.pace * MID_STRIDE,
                over: member.over,
                dir,
                face: 0.0,
                pace: member.pace,
                ramp: false,
                start: timing.capture_start - MID_STRIDE,
                stops: member.stops.map(|secs| timing.capture_start + secs),
                lead: walkers.is_none() && i == 0,
                eyes: false,
            },
            &mut meshes,
            &mut materials,
            &mut images,
            &mut bindposes,
        );
        let mut cues = member.cues;
        cues.sort_by(|a, b| b.0.total_cmp(&a.0));
        commands.entity(chassis).insert(Cues(cues));
        // The game's mark of a visitor's body: what its hands do is laid on
        // bodies that bear it.
        commands.queue(move |world: &mut World| {
            if let Some((root, ..)) = world.get::<Walker>(chassis).map(Walker::errand) {
                world.entity_mut(root).insert(RiggedRoot);
            }
        });
    }
}

/// Ask each member's driver for the gesture whose second has come, until it
/// plays: a body makes one at a time, and none within two seconds of the last
/// one's start. A deed waits for somebody to do it to, as the game's key does,
/// but for a wave, which is seen from afar.
pub(super) fn act(
    clock: Res<Clock>,
    timing: Option<Res<ClipTiming>>,
    company: Company,
    mut cast: Query<(Entity, &GlobalTransform, &Walker, &mut Cues)>,
    mut drives: Query<(&mut Drive, &AvatarDriver)>,
    mut did: MessageWriter<Did>,
    mut emotes: MessageWriter<EmoteRequest>,
) {
    let Some(timing) = timing else {
        return;
    };
    let now = clock.elapsed - timing.capture_start;
    for (chassis, at, walker, mut cues) in &mut cast {
        let Some((second, cue)) = cues.0.last().filter(|(second, _)| *second <= now) else {
            continue;
        };
        let Ok((mut drive, driver)) = drives.get_mut(walker.errand().0) else {
            continue;
        };
        let gesture = match cue {
            Cue::Gesture(gesture) => gesture,
            Cue::Deed(deed) => {
                let (deed, second) = (*deed, *second);
                let feet = at.translation();
                let ahead = Vec2::new(drive.facing.sin(), drive.facing.cos());
                let offers = company.offers(chassis, feet, ahead, true);
                let waves = (deed == Deed::Wave).then(|| Offer {
                    deed,
                    who: String::new(),
                    at: feet,
                });
                let offer = offers.into_iter().find(|offer| offer.deed == deed);
                if let Some(offer) = offer.or(waves) {
                    info!("--cast: {} {} at {now:.2}", deed.word(), offer.who);
                    deeds::does(&offer, chassis, &mut did, &mut emotes);
                    cues.0.pop();
                    if deed == Deed::Wave {
                        // In the game the request itself moves the arm.
                        cues.0.push((second, Cue::Gesture("Greeting".into())));
                    }
                }
                continue;
            }
        };
        if driver
            .0
            .gesture()
            .is_some_and(|(plays, _)| plays == gesture)
        {
            cues.0.pop();
        } else {
            drive.gesture(gesture.as_str());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A place, a bearing, a pace, a stop and gestures in the order they are
    /// written; what is not one of them is refused by name.
    #[test]
    fn a_member_reads_as_it_is_written() {
        let member = Member::read(
            "7:kind=person,strange=0.8 28,-1.6>90 walk=1.2 for=3 do=Greeting@3.5 \
             do=Lie_Down@6 deed=stroke@7",
        )
        .expect("it reads");
        assert_eq!(member.who, "7:kind=person,strange=0.8");
        assert_eq!((member.at, member.over), (Vec2::new(28.0, -1.6), None));
        assert_eq!((member.pace, member.stops), (1.2, Some(3.0)));
        assert_eq!(
            member.cues,
            [
                (3.5, Cue::Gesture("Greeting".into())),
                (6.0, Cue::Gesture("Lie Down".into())),
                (7.0, Cue::Deed(Deed::Stroke)),
            ]
        );
        // East is +X, north is -Z.
        assert!((member.dir() - Vec2::X).length() < 1e-6);
        let north = Member::read("a.json 0,0").expect("a bearing may be left out");
        assert!((north.dir() - Vec2::NEG_Y).length() < 1e-6);
        assert_eq!(north.pace, 0.0);
        let high = Member::read("a.json 3,8.5,-2>10").expect("a height reads");
        assert_eq!((high.at, high.over), (Vec2::new(3.0, -2.0), Some(8.5)));
        for bad in [
            "",
            "a.json",
            "a.json 3",
            "a.json 1,2>x",
            "a.json 1,2,3,4",
            "a.json 1,2 walk=-1",
            "a.json 1,2 do=@2",
            "a.json 1,2 deed=bite@2",
            "a.json 1,2 sings",
        ] {
            assert!(Member::read(bad).is_err(), "{bad:?} should be refused");
        }
    }
}
