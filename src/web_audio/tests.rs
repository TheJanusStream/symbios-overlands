use std::collections::HashSet;
use std::f32::consts::FRAC_PI_2;
use std::time::Duration;

use super::*;

/// The browser, as far as the systems can tell: it records what it is asked
/// to do, ends a voice when a test says so, and treats the clips a test
/// names as still decoding, as having nothing to play, or as ones it cannot
/// decode.
#[derive(Default)]
struct Fake {
    next: VoiceKey,
    live: HashSet<VoiceKey>,
    started: Vec<Started>,
    updates: Vec<(VoiceKey, VoiceParams)>,
    stopped: Vec<VoiceKey>,
    kept_time: Vec<VoiceKey>,
    ended: HashSet<VoiceKey>,
    decoding: HashSet<AssetId<AudioSource>>,
    empty: HashSet<AssetId<AudioSource>>,
    undecodable: HashSet<AssetId<AudioSource>>,
    /// The undecodable clips a start has found so, as the browser finds out.
    refused: HashSet<AssetId<AudioSource>>,
    forgotten: Vec<AssetId<AudioSource>>,
}

struct Started {
    key: VoiceKey,
    clip: AssetId<AudioSource>,
    start: VoiceStart,
    params: VoiceParams,
}

impl Backend for Fake {
    fn start(
        &mut self,
        id: AssetId<AudioSource>,
        _clip: &AudioSource,
        start: &VoiceStart,
        params: &VoiceParams,
    ) -> Start {
        if self.decoding.contains(&id) {
            return Start::Waiting;
        }
        if self.undecodable.contains(&id) {
            self.refused.insert(id);
            return Start::Refused;
        }
        if self.empty.contains(&id) {
            return Start::Nothing;
        }
        let key = self.next;
        self.next += 1;
        self.live.insert(key);
        self.started.push(Started {
            key,
            clip: id,
            start: *start,
            params: *params,
        });
        Start::Playing(key)
    }

    fn update(&mut self, voice: VoiceKey, _old: &VoiceParams, new: &VoiceParams) {
        self.updates.push((voice, *new));
    }

    fn keep_time(&mut self, voice: VoiceKey) {
        self.kept_time.push(voice);
    }

    fn ended(&self, voice: VoiceKey) -> bool {
        !self.live.contains(&voice) || self.ended.contains(&voice)
    }

    fn stop(&mut self, voice: VoiceKey) {
        self.live.remove(&voice);
        self.stopped.push(voice);
    }

    fn refuses(&self, id: AssetId<AudioSource>) -> bool {
        self.refused.contains(&id)
    }

    fn forget(&mut self, id: AssetId<AudioSource>) {
        self.forgotten.push(id);
    }
}

/// An app with the clips' assets, their messages and the systems on the
/// fake browser, and nothing of bevy_audio's: with no device it would play
/// nothing anyway.
fn app() -> App {
    let mut app = App::new();
    app.init_resource::<Assets<AudioSource>>()
        .add_message::<AssetEvent<AudioSource>>();
    install(&mut app, Fake::default());
    app
}

fn clip(app: &mut App) -> Handle<AudioSource> {
    app.world_mut()
        .resource_mut::<Assets<AudioSource>>()
        .add(AudioSource {
            bytes: vec![0u8; 16].into(),
        })
}

fn fake(app: &App) -> &Fake {
    &app.world().non_send::<Voices<Fake>>().backend
}

fn fake_mut(app: &mut App) -> &mut Fake {
    &mut app
        .world_mut()
        .non_send_mut::<Voices<Fake>>()
        .into_inner()
        .backend
}

fn last_update(app: &App) -> VoiceParams {
    fake(app).updates.last().expect("an update").1
}

fn spawn(app: &mut App, bundle: impl Bundle) -> Entity {
    app.world_mut().spawn(bundle).id()
}

#[test]
fn a_new_player_gets_a_sink_and_its_voice_starts_in_the_same_frame() {
    let mut app = app();
    let clip = clip(&mut app);
    let voice = spawn(
        &mut app,
        (
            AudioPlayer::new(clip.clone()),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.5)),
        ),
    );
    app.update();

    let world = app.world();
    assert!(world.get::<AudioSink>(voice).is_some(), "a plain sink");
    assert!(world.get::<SpatialAudioSink>(voice).is_none());
    assert!(world.get::<WebPending>(voice).is_none(), "it has started");
    let started = &fake(&app).started;
    assert_eq!(started.len(), 1);
    assert_eq!(started[0].clip, clip.id());
    assert_eq!(
        started[0].start,
        VoiceStart {
            looping: true,
            offset: 0.0,
            length: None,
            spatial: false,
            clock: None,
        }
    );
    assert_eq!(
        started[0].params,
        VoiceParams {
            gain: 0.5,
            rate: 1.0,
            position: None,
        }
    );
}

/// bevy_audio's `play_queued_audio_system` runs after transform propagation
/// and builds a sink for every player that has none. A probe in its place,
/// with the transform systems there to order against, finds none: not for a
/// player spawned before `PostUpdate`, nor for one spawned in `Last`, where
/// the voice budget brings voices back.
#[test]
fn bevy_audio_finds_every_player_claimed() {
    #[derive(Resource, Default)]
    struct Seen(usize);

    #[derive(Resource)]
    struct Late(Handle<AudioSource>);

    fn probe(players: Query<(), Unclaimed>, mut seen: ResMut<Seen>) {
        seen.0 += players.iter().count();
    }

    fn bring_back(mut commands: Commands, late: Res<Late>, mut done: Local<bool>) {
        if !*done {
            commands.spawn((
                AudioPlayer::new(late.0.clone()),
                PlaybackSettings::LOOP.with_spatial(true),
                Transform::from_xyz(2.0, 0.0, 0.0),
            ));
            *done = true;
        }
    }

    let mut app = app();
    let clip = clip(&mut app);
    app.add_plugins(TransformPlugin)
        .init_resource::<Seen>()
        .insert_resource(Late(clip.clone()))
        .add_systems(PostUpdate, probe.after(TransformSystems::Propagate))
        .add_systems(Last, bring_back);
    spawn(
        &mut app,
        (AudioPlayer::new(clip.clone()), PlaybackSettings::LOOP),
    );
    spawn(
        &mut app,
        (
            AudioPlayer::new(clip),
            PlaybackSettings::DESPAWN.with_spatial(true),
            Transform::default(),
        ),
    );
    app.update();
    app.update();
    app.update();

    assert_eq!(app.world().resource::<Seen>().0, 0);
    assert_eq!(fake(&app).started.len(), 3);
}

#[test]
fn a_sink_is_set_up_as_bevy_audio_sets_one_up() {
    let mut app = app();
    app.insert_resource(GlobalVolume::new(Volume::Linear(0.5)));
    let clip = clip(&mut app);
    let voice = spawn(
        &mut app,
        (
            AudioPlayer::new(clip),
            PlaybackSettings {
                volume: Volume::Linear(0.5),
                speed: 1.5,
                muted: true,
                paused: true,
                ..PlaybackSettings::LOOP
            },
        ),
    );
    app.update();

    let sink = app.world().get::<AudioSink>(voice).expect("a sink");
    assert!(sink.is_muted() && sink.is_paused());
    assert_eq!(
        sink.volume(),
        Volume::Linear(0.25),
        "what an unmute restores"
    );
    assert_eq!(sink.speed(), 1.5);
    let params = fake(&app).started[0].params;
    assert_eq!((params.gain, params.rate), (0.0, 0.0), "silent and held");

    let mut sink = app.world_mut().get_mut::<AudioSink>(voice).expect("a sink");
    sink.unmute();
    sink.play();
    app.update();
    let params = last_update(&app);
    assert_eq!((params.gain, params.rate), (0.25, 1.5));
}

#[test]
fn volume_mute_and_pause_reach_the_browser_and_nothing_else_does() {
    let mut app = app();
    let clip = clip(&mut app);
    let voice = spawn(&mut app, (AudioPlayer::new(clip), PlaybackSettings::LOOP));
    app.update();
    app.update();
    assert!(
        fake(&app).updates.is_empty(),
        "an unchanged sink sends nothing"
    );

    fn sink(app: &mut App, voice: Entity) -> Mut<'_, AudioSink> {
        app.world_mut().get_mut::<AudioSink>(voice).expect("a sink")
    }
    sink(&mut app, voice).set_volume(Volume::Linear(0.25));
    app.update();
    assert_eq!(last_update(&app).gain, 0.25);

    sink(&mut app, voice).mute();
    app.update();
    assert_eq!(last_update(&app).gain, 0.0, "muted");
    sink(&mut app, voice).set_volume(Volume::Linear(0.75));
    app.update();
    assert_eq!(fake(&app).updates.len(), 2, "a muted sink's volume waits");
    sink(&mut app, voice).unmute();
    app.update();
    assert_eq!(last_update(&app).gain, 0.75);

    sink(&mut app, voice).pause();
    app.update();
    let paused = last_update(&app);
    assert_eq!((paused.gain, paused.rate), (0.0, 0.0), "silent and held");
    sink(&mut app, voice).play();
    app.update();
    let playing = last_update(&app);
    assert_eq!((playing.gain, playing.rate), (0.75, 1.0));
}

#[test]
fn a_spatial_voice_is_placed_against_the_listener_at_its_own_scale() {
    let mut app = app();
    // The camera's listener, its ears swapped for rodio: the middle of the
    // two ears is where it stands either way.
    spawn(
        &mut app,
        (
            crate::camera::camera_listener(),
            GlobalTransform::from_translation(Vec3::X),
        ),
    );
    let clip = clip(&mut app);
    let scaled = spawn(
        &mut app,
        (
            AudioPlayer::new(clip.clone()),
            PlaybackSettings::LOOP
                .with_spatial(true)
                .with_spatial_scale(SpatialScale::new(0.5)),
            GlobalTransform::from_translation(Vec3::new(5.0, 2.0, 0.0)),
        ),
    );
    spawn(
        &mut app,
        (
            AudioPlayer::new(clip),
            PlaybackSettings::LOOP.with_spatial(true),
            GlobalTransform::from_translation(Vec3::new(1.0, 0.0, -3.0)),
        ),
    );
    app.update();

    assert!(app.world().get::<SpatialAudioSink>(scaled).is_some());
    let placed: Vec<_> = fake(&app)
        .started
        .iter()
        .map(|started| (started.start.spatial, started.params.position))
        .collect();
    assert!(
        placed.contains(&(true, Some(Vec3::new(2.0, 1.0, 0.0)))),
        "{placed:?}"
    );
    assert!(
        placed.contains(&(true, Some(Vec3::new(0.0, 0.0, -3.0)))),
        "{placed:?}"
    );

    *app.world_mut()
        .get_mut::<GlobalTransform>(scaled)
        .expect("a transform") = GlobalTransform::from_translation(Vec3::new(9.0, 0.0, 0.0));
    app.update();
    assert_eq!(last_update(&app).position, Some(Vec3::new(4.0, 0.0, 0.0)));
}

/// The browser's listener never turns: a voice is placed in the camera's own
/// frame, ahead down -Z and right along +X, wherever the camera looks, and a
/// turn of the camera moves it.
#[test]
fn a_spatial_voice_is_placed_as_the_camera_sees_it() {
    let mut app = app();
    // Turned a quarter to the left: the camera looks down -X, with -Z on its
    // right.
    let camera = spawn(
        &mut app,
        (
            SpatialListener::default(),
            GlobalTransform::from(Transform::from_rotation(Quat::from_rotation_y(FRAC_PI_2))),
        ),
    );
    let clip = clip(&mut app);
    let ahead = spawn(
        &mut app,
        (
            AudioPlayer::new(clip.clone()),
            PlaybackSettings::LOOP.with_spatial(true),
            GlobalTransform::from_translation(Vec3::new(-3.0, 0.0, 0.0)),
        ),
    );
    spawn(
        &mut app,
        (
            AudioPlayer::new(clip),
            PlaybackSettings::LOOP.with_spatial(true),
            GlobalTransform::from_translation(Vec3::new(0.0, 1.0, -2.0)),
        ),
    );
    app.update();

    let placed: Vec<Vec3> = fake(&app)
        .started
        .iter()
        .filter_map(|started| started.params.position)
        .collect();
    let found = |at: Vec3| placed.iter().any(|place| place.abs_diff_eq(at, 1e-5));
    assert!(found(Vec3::new(0.0, 0.0, -3.0)), "ahead: {placed:?}");
    assert!(found(Vec3::new(2.0, 1.0, 0.0)), "right and up: {placed:?}");

    *app.world_mut()
        .get_mut::<GlobalTransform>(camera)
        .expect("a transform") = GlobalTransform::IDENTITY;
    app.update();
    let ahead_key = fake(&app)
        .started
        .iter()
        .find(|started| {
            started
                .params
                .position
                .is_some_and(|at| at.abs_diff_eq(Vec3::new(0.0, 0.0, -3.0), 1e-5))
        })
        .expect("the voice ahead")
        .key;
    let (_, turned) = fake(&app)
        .updates
        .iter()
        .rev()
        .find(|(key, _)| *key == ahead_key)
        .expect("an update for the voice ahead");
    let at = turned.position.expect("a place");
    assert!(
        at.abs_diff_eq(Vec3::new(-3.0, 0.0, 0.0), 1e-5),
        "now on the left: {at}"
    );
    assert!(app.world().get::<SpatialAudioSink>(ahead).is_some());
}

#[test]
fn a_voice_glides_unless_its_way_passes_close_by_the_listener() {
    let right = Vec3::new(5.0, 0.0, 0.0);
    assert!(!jumps(right, Vec3::new(4.0, 0.0, -1.0)), "a step");
    assert!(
        !jumps(right, Quat::from_rotation_y(0.2) * right),
        "a frame's turn"
    );
    assert!(
        !jumps(Vec3::new(0.0, 0.0, -8.0), Vec3::new(0.0, 0.0, -2.0)),
        "straight toward the listener"
    );
    assert!(jumps(right, -right), "across the listener");
    assert!(
        jumps(right, Quat::from_rotation_y(FRAC_PI_2) * right),
        "a quarter turn passes at 0.71 of the way out"
    );
}

#[test]
fn a_one_shot_that_ends_goes_as_its_mode_says() {
    let mut app = app();
    let clip = clip(&mut app);
    let despawn = spawn(
        &mut app,
        (AudioPlayer::new(clip.clone()), PlaybackSettings::DESPAWN),
    );
    let remove = spawn(
        &mut app,
        (
            Name::new("keeps the rest"),
            AudioPlayer::new(clip.clone()),
            PlaybackSettings::REMOVE.with_spatial(true),
        ),
    );
    let once = spawn(&mut app, (AudioPlayer::new(clip), PlaybackSettings::ONCE));
    app.update();
    let keys: Vec<VoiceKey> = fake(&app)
        .started
        .iter()
        .map(|started| started.key)
        .collect();
    assert_eq!(keys.len(), 3);
    fake_mut(&mut app).ended.extend(keys.iter().copied());
    app.update();

    let world = app.world();
    assert!(world.get_entity(despawn).is_err(), "despawned");
    assert!(world.get::<Name>(remove).is_some(), "the entity stays");
    assert!(world.get::<AudioPlayer>(remove).is_none());
    assert!(world.get::<SpatialAudioSink>(remove).is_none());
    assert!(world.get::<PlaybackSettings>(remove).is_none());
    assert!(
        world.get::<AudioSink>(once).is_some(),
        "a once player keeps its sink"
    );
    let stopped: HashSet<VoiceKey> = fake(&app).stopped.iter().copied().collect();
    assert_eq!(stopped, keys.iter().copied().collect::<HashSet<VoiceKey>>());

    app.update();
    assert_eq!(fake(&app).started.len(), 3, "nothing starts again");
}

/// The voice budget's hold-back and bring-back (#1562): the player, its
/// settings and its sink go; later the player comes back, silent, to fade in.
#[test]
fn a_held_back_voice_stops_and_one_brought_back_starts_afresh() {
    let mut app = app();
    let clip = clip(&mut app);
    let settings = PlaybackSettings::LOOP.with_spatial(true);
    let voice = spawn(
        &mut app,
        (
            AudioPlayer::new(clip.clone()),
            settings,
            GlobalTransform::IDENTITY,
        ),
    );
    app.update();
    app.world_mut()
        .entity_mut(voice)
        .remove::<(AudioPlayer, PlaybackSettings, AudioSink, SpatialAudioSink)>();
    app.update();
    assert_eq!(fake(&app).stopped, vec![0], "held back");

    app.world_mut().entity_mut(voice).insert((
        AudioPlayer::new(clip),
        PlaybackSettings {
            volume: Volume::SILENT,
            ..settings
        },
    ));
    app.update();
    let started = &fake(&app).started;
    assert_eq!(started.len(), 2);
    assert_eq!(
        (started[1].key, started[1].params.gain),
        (1, 0.0),
        "afresh, silent"
    );
}

/// bevy_audio builds a new sink for a player whose sink was taken, and plays
/// the clip from its start; the voice that was playing stops.
#[test]
fn a_player_whose_sink_is_taken_starts_again_and_its_old_voice_stops() {
    let mut app = app();
    let clip = clip(&mut app);
    let voice = spawn(&mut app, (AudioPlayer::new(clip), PlaybackSettings::LOOP));
    app.update();
    app.world_mut().entity_mut(voice).remove::<AudioSink>();
    app.update();

    assert_eq!(fake(&app).started.len(), 2);
    assert_eq!(fake(&app).stopped, vec![0]);
    assert!(fake(&app).live.contains(&1));
}

/// A bevy_audio sound goes with its sink at once, whether or not what is to
/// play next is ready: the old voice does not wait for the new clip.
#[test]
fn a_voice_whose_sink_is_taken_stops_at_once_though_its_new_clip_has_not_loaded() {
    let mut app = app();
    let first = clip(&mut app);
    let voice = spawn(&mut app, (AudioPlayer::new(first), PlaybackSettings::LOOP));
    app.update();
    let second = app
        .world()
        .resource::<Assets<AudioSource>>()
        .reserve_handle();
    app.world_mut()
        .entity_mut(voice)
        .remove::<AudioSink>()
        .insert(AudioPlayer::new(second.clone()));
    app.update();
    assert_eq!(fake(&app).stopped, vec![0], "the old voice stops");
    assert_eq!(fake(&app).started.len(), 1, "the new clip has not loaded");
    assert!(app.world().get::<WebPending>(voice).is_some());

    app.world_mut()
        .resource_mut::<Assets<AudioSource>>()
        .insert(
            second.id(),
            AudioSource {
                bytes: vec![0u8; 16].into(),
            },
        )
        .expect("the reserved id");
    app.update();
    let started = &fake(&app).started;
    assert_eq!(started.len(), 2);
    assert_eq!(started[1].clip, second.id());
}

#[test]
fn a_voice_waits_for_its_clip_to_load() {
    let mut app = app();
    let handle = app
        .world()
        .resource::<Assets<AudioSource>>()
        .reserve_handle();
    let voice = spawn(
        &mut app,
        (AudioPlayer::new(handle.clone()), PlaybackSettings::LOOP),
    );
    app.update();
    app.update();
    assert!(fake(&app).started.is_empty());
    assert!(
        app.world().get::<WebPending>(voice).is_some(),
        "still waiting"
    );

    app.world_mut()
        .resource_mut::<Assets<AudioSource>>()
        .insert(
            handle.id(),
            AudioSource {
                bytes: vec![0u8; 16].into(),
            },
        )
        .expect("the reserved id");
    app.update();
    assert_eq!(fake(&app).started.len(), 1);
    assert!(app.world().get::<WebPending>(voice).is_none());
}

#[test]
fn a_voice_waits_while_the_browser_decodes_its_clip() {
    let mut app = app();
    let clip = clip(&mut app);
    fake_mut(&mut app).decoding.insert(clip.id());
    let voice = spawn(
        &mut app,
        (AudioPlayer::new(clip), PlaybackSettings::DESPAWN),
    );
    app.update();
    app.update();
    assert!(fake(&app).started.is_empty());
    assert!(
        app.world().get::<WebPending>(voice).is_some(),
        "still waiting"
    );

    fake_mut(&mut app).decoding.clear();
    app.update();
    assert_eq!(fake(&app).started.len(), 1);
    assert!(app.world().get::<WebPending>(voice).is_none());
}

#[test]
fn a_one_shot_with_nothing_to_play_ends_at_once_and_such_a_loop_stays_silent() {
    let mut app = app();
    let clip = clip(&mut app);
    fake_mut(&mut app).empty.insert(clip.id());
    let one_shot = spawn(
        &mut app,
        (AudioPlayer::new(clip.clone()), PlaybackSettings::DESPAWN),
    );
    let looping = spawn(&mut app, (AudioPlayer::new(clip), PlaybackSettings::LOOP));
    app.update();
    app.update();

    assert!(app.world().get_entity(one_shot).is_err(), "despawned");
    assert!(app.world().get::<AudioSink>(looping).is_some());
    assert!(
        app.world().get::<WebPending>(looping).is_none(),
        "not tried again"
    );
    assert!(fake(&app).started.is_empty());
}

/// bevy_audio plays every clip Overlands has, with rodio: a clip the browser
/// cannot decode goes back to it, and the claim passes the clip by from then
/// on, for that player and every later one.
#[test]
fn a_clip_the_browser_cannot_decode_goes_back_to_bevy_audio() {
    let mut app = app();
    let clip = clip(&mut app);
    fake_mut(&mut app).undecodable.insert(clip.id());
    let first = spawn(
        &mut app,
        (
            AudioPlayer::new(clip.clone()),
            PlaybackSettings::LOOP.with_spatial(true),
            GlobalTransform::IDENTITY,
        ),
    );
    app.update();
    let world = app.world();
    assert!(
        world.get::<SpatialAudioSink>(first).is_none(),
        "its sink is bevy_audio's to build"
    );
    assert!(world.get::<WebPending>(first).is_none());

    let second = spawn(
        &mut app,
        (AudioPlayer::new(clip), PlaybackSettings::DESPAWN),
    );
    app.update();
    let world = app.world();
    assert!(
        world.get::<SpatialAudioSink>(first).is_none(),
        "not claimed again"
    );
    assert!(
        world.get::<AudioSink>(second).is_none(),
        "nor a later player of it"
    );
    assert!(fake(&app).started.is_empty());
}

/// How a player that slipped past the claim is told: a sink the claim made
/// never has a sound queued, and one bevy_audio built has its clip queued
/// while it plays.
#[test]
fn only_a_sink_bevy_audio_built_has_a_sound_queued() {
    let (detached, _never_pulled) = rodio::Player::new();
    assert!(!queued(Some(&AudioSink::new(detached)), None));
    assert!(!queued(None, Some(&detached_spatial_sink())));

    let (player, _output) = rodio::Player::new();
    player.append(rodio::source::Zero::new(
        NonZeroU16::MIN,
        NonZeroU32::MIN.saturating_add(44_099),
    ));
    assert!(queued(Some(&AudioSink::new(player)), None));
}

#[test]
fn a_clip_that_changes_or_goes_is_forgotten() {
    let mut app = app();
    let clip = clip(&mut app);
    let id = clip.id();
    app.world_mut().write_message(AssetEvent::Modified { id });
    app.world_mut().write_message(AssetEvent::Added { id });
    app.update();
    app.world_mut().write_message(AssetEvent::Unused { id });
    app.update();
    assert_eq!(fake(&app).forgotten, vec![id, id]);
}

#[test]
fn a_voice_plays_its_window_of_the_clip() {
    let start = |offset: f64, length: Option<f64>| VoiceStart {
        looping: true,
        offset,
        length,
        spatial: false,
        clock: None,
    };
    assert_eq!(window(&start(0.0, None), 2.0), (0.0, 2.0), "the whole clip");
    assert_eq!(
        window(&start(0.5, None), 2.0),
        (0.5, 2.0),
        "from its loop start"
    );
    assert_eq!(
        window(&start(0.5, Some(1.0)), 2.0),
        (0.5, 1.5),
        "for its length"
    );
    assert_eq!(
        window(&start(0.5, Some(9.0)), 2.0),
        (0.5, 2.0),
        "not past the end"
    );
    assert_eq!(window(&start(3.0, None), 2.0), (2.0, 2.0), "nothing left");
    let from_settings = start_of(
        &PlaybackSettings::LOOP
            .with_start_position(Duration::from_millis(250))
            .with_duration(Duration::from_secs(1)),
        false,
        None,
    );
    assert_eq!(from_settings, start(0.25, Some(1.0)));
}

/// A sound with a place on the wall clock tells the browser so, and one that
/// rests is asked after in every frame it plays, to arm its next pass.
#[test]
fn a_clocked_voice_starts_by_its_clock_and_a_resting_one_is_kept_in_time() {
    let mut app = app();
    let clip = clip(&mut app);
    let loops = SoundClock::looping(1, 0.0, 9.0).expect("a loop");
    let rests = SoundClock::resting(1, 9.0, (60.0, 90.0)).expect("a clock");
    for clock in [loops, rests] {
        spawn(
            &mut app,
            (
                AudioPlayer::new(clip.clone()),
                PlaybackSettings::LOOP,
                clock,
            ),
        );
    }
    app.update();
    app.update();
    app.update();
    let fake = fake(&app);
    let key = |clock| {
        let started = fake.started.iter().find(|s| s.start.clock == Some(clock));
        started.expect("started by its clock").key
    };
    assert_ne!(key(loops), key(rests));
    assert_eq!(fake.kept_time, vec![key(rests); 2]);
}
