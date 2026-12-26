//! The world behind the sign-in card is the one the card leads to (#2076).
//!
//! Somebody who follows a link sees the world the link goes to, and somebody
//! who comes without one sees the first world on the door's list. It is built
//! by the same pipeline as the demo world of [`super`], and "Visit" only takes
//! the card away: the world behind it is the visit's own, already built, seen
//! from where the visitor will stand.
//!
//! **Which world, and when.** The card decides ([`BackdropWish`], mirrored by
//! `ui::login::mirror_backdrop_wish`), and names a world only once its owner
//! is known to be open to guests: before that answer nothing of the world is
//! asked for, and after a refusal the demo world comes instead. So it does
//! when the world's record cannot be read, or when all of it takes longer
//! than [`WAIT_SECS`].
//!
//! **Built as a guest sees it.** Nobody has signed in yet, so the pictures and
//! sounds of other websites stay off ([`BuiltAhead::visit`]) and the light is
//! a guest's.
//!
//! **Who keeps it** ([`keeps_the_world`]): a visit without signing in to this
//! very world. Everybody else - who signs in, or visits another world - finds
//! it gone, as the demo world always went.

use bevy::prelude::*;
use bevy::tasks::Task;
use bevy_panorbit_camera::PanOrbitCamera;

use crate::boot_params::TargetPos;
use crate::diagnostics::event::FetchStatus;
use crate::guest::GuestVisit;
use crate::loading::fetch::LoadedRecord;
use crate::pds::{FetchError, RoomRecord};
use crate::state::{CurrentRoomDid, PendingSpawnPlacement, StoredRoomRecord};
use crate::terrain::FinishedHeightMap;

/// How long the backdrop waits for the card's world - the owner's answer and
/// the record together - before the demo world comes instead (s). The card
/// stands over its plain sky meanwhile, and works.
const WAIT_SECS: f64 = 8.0;

/// A world the card leads to, and where its visitor will stand.
#[derive(Clone, Debug, PartialEq)]
pub struct AheadOf {
    /// The world's account.
    pub did: String,
    /// The spot and the facing the link carries, if it does.
    pub pos: Option<TargetPos>,
    pub yaw_deg: Option<f32>,
}

/// What the card wants behind it. Written by
/// `ui::login::mirror_backdrop_wish` alone, guarded (#879).
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub enum BackdropWish {
    /// Not known yet: the owner's answer is still out.
    #[default]
    Undecided,
    /// This world, whose owner is open to guests.
    World(AheadOf),
    /// No world of anybody's.
    Demo,
}

/// The world standing behind the card, built ahead of a visit to it. Goes
/// with the sign-in screen, or, where the visit keeps the world, with the
/// loading that follows.
#[derive(Resource, Debug)]
pub struct BuiltAhead {
    of: AheadOf,
    /// What reading its record found, for the loading page's own account.
    pub(crate) status: FetchStatus,
    /// The visit it is built for, before there is one: a guest's, with other
    /// websites' pictures and sounds off.
    pub(crate) visit: GuestVisit,
    view: Option<ArrivalView>,
    in_view: bool,
}

impl BuiltAhead {
    fn new(of: AheadOf, status: FetchStatus) -> Self {
        Self {
            of,
            status,
            visit: GuestVisit::new(crate::guest::guest_did(0)),
            view: None,
            in_view: false,
        }
    }

    /// The account whose world it is.
    pub(crate) fn did(&self) -> &str {
        &self.of.did
    }

    /// Whether its land is there to be seen: until then the loading page
    /// stands in front of nothing.
    pub(crate) fn is_in_view(&self) -> bool {
        self.in_view
    }

    /// Whether nobody has saved it: what stands there is what its account's
    /// name grows.
    pub(crate) fn is_unsaved(&self) -> bool {
        self.status == FetchStatus::NotBuiltYet
    }

    /// Whether the visit that begins is one to this very world.
    pub(super) fn is_kept_by(
        &self,
        guest: Option<&GuestVisit>,
        room: Option<&CurrentRoomDid>,
    ) -> bool {
        guest.is_some() && room.is_some_and(|room| room.0 == self.of.did)
    }

    /// A saved world of `did`, its land not yet to be seen.
    pub fn saved(did: &str) -> Self {
        let of = AheadOf {
            did: did.to_owned(),
            pos: None,
            yaw_deg: None,
        };
        Self::new(of, FetchStatus::Ok)
    }

    /// One nobody has saved, for the tests of those who ask.
    #[cfg(test)]
    pub(crate) fn unsaved(did: &str) -> Self {
        Self {
            status: FetchStatus::NotBuiltYet,
            ..Self::saved(did)
        }
    }

    /// One in view or not, for the tests of those who ask.
    #[cfg(test)]
    pub(crate) fn with_land(did: &str, in_view: bool) -> Self {
        Self {
            in_view,
            ..Self::saved(did)
        }
    }
}

/// Where the camera stands when the visitor has just arrived.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ArrivalView {
    focus: Vec3,
    /// `None` where neither the link nor the world chose a facing: the
    /// arrival leaves the camera's own.
    yaw: Option<f32>,
    pitch: f32,
}

/// The view a visitor of `of` arrives with, by the spawn's own pose - or
/// `None` where the world sets no landing, and arrivals are scattered.
fn arrival_view(
    of: &AheadOf,
    record: &RoomRecord,
    ground: &FinishedHeightMap,
) -> Option<ArrivalView> {
    let placement = (of.pos.is_some() || of.yaw_deg.is_some()).then_some(PendingSpawnPlacement {
        pos: of.pos,
        yaw_deg: of.yaw_deg,
    });
    let spot_is_known = match &placement {
        Some(placement) => placement.pos.is_some(),
        None => record.default_landing.is_some(),
    };
    if !spot_is_known {
        return None;
    }
    // Every guest is a person, and stands as one.
    let person = crate::guest::guest_avatar(&crate::guest::guest_did(0));
    let pose = crate::player::spawn_pose(
        placement.as_ref(),
        Some(record),
        ground,
        crate::player::set_down_height(&person.locomotion),
    );
    Some(ArrivalView {
        focus: pose.transform.translation,
        yaw: pose
            .facing_chosen
            .then(|| crate::camera::yaw_behind(pose.transform.rotation))
            .flatten(),
        pitch: pose.pitch.unwrap_or(crate::basis::view::ORBIT_PITCH),
    })
}

/// Hold the camera where the visitor will arrive. Cut to it when the land
/// lands, and eased back to it after somebody has turned it. Whether there is
/// such a view: the demo world's slow orbit does for a world without one.
pub(super) fn hold_arrival_view(
    ahead: &mut ResMut<BuiltAhead>,
    record: Option<&Res<crate::state::LiveRoomRecord>>,
    ground: Option<&Res<FinishedHeightMap>>,
    cams: &mut Query<&mut PanOrbitCamera>,
) -> bool {
    let mut cut = false;
    if let (Some(record), Some(ground)) = (record, ground)
        && (!ahead.in_view || record.is_changed() || ground.is_changed())
    {
        let view = arrival_view(&ahead.of, &record.0, ground);
        if !ahead.in_view || ahead.view != view {
            ahead.view = view;
            ahead.in_view = true;
            cut = true;
        }
    }
    let Some(view) = ahead.view else {
        return false;
    };
    for mut cam in cams.iter_mut() {
        cam.target_focus = view.focus;
        cam.target_radius = crate::basis::view::ORBIT_RADIUS;
        cam.target_pitch = view.pitch;
        if let Some(yaw) = view.yaw {
            cam.target_yaw = yaw;
        }
        if cut {
            cam.focus = view.focus;
            cam.radius = Some(crate::basis::view::ORBIT_RADIUS);
            cam.pitch = Some(view.pitch);
            if let Some(yaw) = view.yaw {
                cam.yaw = Some(yaw);
            }
            cam.force_update = true;
        }
    }
    true
}

/// What the backdrop does next.
pub(super) enum Next {
    Wait,
    Demo,
    /// This world, with what its account has saved for it.
    World(AheadOf, Option<Box<RoomRecord>>),
}

type RecordTask = Task<Result<Option<RoomRecord>, FetchError>>;

/// The way to the world behind the card, this showing of the sign-in screen.
#[derive(Resource, Default)]
pub struct AheadLoad {
    /// When the screen first stood idle.
    since: Option<f64>,
    fetch: Option<(AheadOf, RecordTask)>,
    gave_up: bool,
}

impl AheadLoad {
    /// One step at `now`: the record of the world the card wants is asked for
    /// once, through `fetch`, and the demo world comes for good where there
    /// is no such world, or it does not come.
    pub(super) fn next(
        &mut self,
        wish: Option<&BackdropWish>,
        now: f64,
        fetch: impl FnOnce(String) -> RecordTask,
    ) -> Next {
        let since = *self.since.get_or_insert(now);
        if self.gave_up {
            return Next::Demo;
        }
        let of = match wish {
            None | Some(BackdropWish::Demo) => return Next::Demo,
            Some(_) if now - since > WAIT_SECS => {
                info!("Attract backdrop: the card's world took too long");
                return self.give_up();
            }
            Some(BackdropWish::Undecided) => return Next::Wait,
            Some(BackdropWish::World(of)) => of,
        };
        let (_, task) = match &mut self.fetch {
            Some(asked) if asked.0 == *of => asked,
            asked => asked.insert((of.clone(), fetch(of.did.clone()))),
        };
        let Some(answer) = futures_lite::future::block_on(futures_lite::future::poll_once(task))
        else {
            return Next::Wait;
        };
        self.fetch = None;
        match answer {
            Ok(record) => Next::World(of.clone(), record.map(Box::new)),
            // Not why: a decoder's words quote the record (#1432).
            Err(_) => {
                info!("Attract backdrop: the card's world could not be read");
                self.give_up()
            }
        }
    }

    fn give_up(&mut self) -> Next {
        self.gave_up = true;
        self.fetch = None;
        Next::Demo
    }

    /// After "Change the view", which asked for something else than the
    /// card's world.
    pub(super) fn for_the_demo_only() -> Self {
        Self {
            gave_up: true,
            ..Self::default()
        }
    }
}

/// Stand `of`'s world behind the card: its record, or the land its account's
/// name grows where nothing was saved, as the loading gate would install it.
pub(super) fn install(commands: &mut Commands, of: AheadOf, record: Option<Box<RoomRecord>>) {
    info!("Attract backdrop: seeding the card's world {}", of.did);
    let (record, status) = match record {
        Some(record) => (*record, FetchStatus::Ok),
        None => (RoomRecord::default_for(&of.did), FetchStatus::NotBuiltYet),
    };
    LoadedRecord::install(record, commands);
    commands.insert_resource(CurrentRoomDid(of.did.clone()));
    commands.insert_resource(BuiltAhead::new(of, status));
    commands.insert_resource(super::AttractScene);
}

/// Run condition: the sign-in screen goes over to a visit of the very world
/// that stands behind it, which keeps it.
pub fn keeps_the_world(
    ahead: Option<Res<BuiltAhead>>,
    guest: Option<Res<GuestVisit>>,
    room: Option<Res<CurrentRoomDid>>,
) -> bool {
    ahead.is_some_and(|ahead| ahead.is_kept_by(guest.as_deref(), room.as_deref()))
}

/// Forget what came with the world built ahead and is not a part of the
/// demo's own sweep: its saved copy, its light, its sounds and the pictures
/// fetched as a guest. The account it belonged to is the caller's to forget:
/// on the way out of the sign-in screen it is already the next world's.
pub(super) fn discard(commands: &mut Commands) {
    commands.remove_resource::<BuiltAhead>();
    commands.remove_resource::<StoredRoomRecord>();
    commands.insert_resource(crate::visit_light::VisitLight::default());
    commands.insert_resource(crate::world_builder::audio_resolver::BlobAudioCache::default());
    commands.queue(|world: &mut World| {
        if let Some(mut images) =
            world.get_resource_mut::<crate::world_builder::image_cache::BlobImageCache>()
        {
            images.clear();
        }
        // A bake still running would put its bed under the next world.
        let bakes: Vec<Entity> = world
            .query_filtered::<Entity, With<crate::loading::AmbientBakeTask>>()
            .iter(world)
            .collect();
        for bake in bakes {
            world.despawn(bake);
        }
    });
}

/// `OnExit(Loading)`: the world built ahead is the visit's now.
pub(super) fn forget_built_ahead(mut commands: Commands) {
    commands.remove_resource::<BuiltAhead>();
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALICE: &str = "did:plc:abcdefghijklmnopqrstuvwx";

    fn of(did: &str) -> AheadOf {
        AheadOf {
            did: did.into(),
            pos: None,
            yaw_deg: None,
        }
    }

    fn answered(answer: Result<Option<RoomRecord>, FetchError>) -> RecordTask {
        bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default)
            .spawn(async move { answer })
    }

    fn never() -> RecordTask {
        bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default)
            .spawn(std::future::pending())
    }

    /// The steps until one is not [`Next::Wait`], a tenth of a second apart.
    fn settle(
        load: &mut AheadLoad,
        wish: &BackdropWish,
        answer: fn() -> RecordTask,
    ) -> (Next, f64) {
        for tenth in 0..600 {
            let now = f64::from(tenth) / 10.0;
            match load.next(Some(wish), now, |_| answer()) {
                Next::Wait => std::thread::sleep(std::time::Duration::from_millis(1)),
                next => return (next, now),
            }
        }
        panic!("nothing ever came");
    }

    /// **Nothing is asked for before the owner's answer**, and a card that
    /// never learns it, a world that never comes and one that cannot be read
    /// all leave the demo world.
    #[test]
    fn a_world_is_asked_for_only_once_the_card_names_it() {
        let mut load = AheadLoad::default();
        let next = load.next(Some(&BackdropWish::Undecided), 0.0, |did| {
            panic!("{did} asked for before its owner's answer")
        });
        assert!(matches!(next, Next::Wait));
        let next = load.next(Some(&BackdropWish::Undecided), WAIT_SECS + 0.1, |_| never());
        assert!(
            matches!(next, Next::Demo),
            "the card stands over a sky for ever"
        );

        let next = AheadLoad::default().next(Some(&BackdropWish::Demo), 0.0, |did| {
            panic!("{did} asked for after a refusal")
        });
        assert!(matches!(next, Next::Demo));

        let alice = BackdropWish::World(of(ALICE));
        let (next, at) = settle(&mut AheadLoad::default(), &alice, never);
        assert!(matches!(next, Next::Demo));
        assert!(at > WAIT_SECS, "gave up after {at} s");

        let mut load = AheadLoad::default();
        let failed = || answered(Err(FetchError::Decode("secret words".into())));
        let (next, _) = settle(&mut load, &alice, failed);
        assert!(matches!(next, Next::Demo));
        let next = load.next(Some(&alice), 1.0, |did| panic!("{did} asked for again"));
        assert!(
            matches!(next, Next::Demo),
            "the demo world would be replaced"
        );
    }

    #[test]
    fn a_saved_world_and_an_unsaved_one_both_come() {
        let alice = BackdropWish::World(of(ALICE));
        let saved = || answered(Ok(Some(crate::seeded_defaults::build_room_for_did(""))));
        let (next, _) = settle(&mut AheadLoad::default(), &alice, saved);
        assert!(matches!(next, Next::World(world, Some(_)) if world.did == ALICE));
        let (next, _) = settle(&mut AheadLoad::default(), &alice, || answered(Ok(None)));
        assert!(matches!(next, Next::World(_, None)));
    }

    /// What stands behind the card is all the loading gate would have
    /// installed: the record twice, and whose it is.
    #[test]
    fn the_installed_world_is_the_one_a_visit_loads() {
        let mut world = World::new();
        let mut queue = bevy::ecs::world::CommandQueue::default();
        install(&mut Commands::new(&mut queue, &world), of(ALICE), None);
        queue.apply(&mut world);
        assert_eq!(world.resource::<CurrentRoomDid>().0, ALICE);
        assert!(world.contains_resource::<crate::state::LiveRoomRecord>());
        assert!(world.contains_resource::<StoredRoomRecord>());
        assert!(world.contains_resource::<super::super::AttractScene>());
        let ahead = world.resource::<BuiltAhead>();
        assert_eq!(ahead.status, FetchStatus::NotBuiltYet);
        assert!(!ahead.visit.external_media, "built as an account sees it");
    }

    /// **Only a visit to this very world keeps it**: not one to another, and
    /// not a sign-in, not even one that lands here.
    #[test]
    fn a_world_is_kept_by_its_own_visit_alone() {
        use bevy::ecs::system::RunSystemOnce;
        for (guest, room, kept) in [
            (true, Some(ALICE), true),
            (true, Some("did:plc:other"), false),
            (true, None, false),
            (false, Some(ALICE), false),
        ] {
            let mut world = World::new();
            world.insert_resource(BuiltAhead::saved(ALICE));
            if guest {
                world.insert_resource(GuestVisit::new(crate::guest::guest_did(1)));
            }
            if let Some(room) = room {
                world.insert_resource(CurrentRoomDid(room.into()));
            }
            assert_eq!(
                world.run_system_once(keeps_the_world).unwrap(),
                kept,
                "guest {guest}, room {room:?}"
            );
        }
    }

    /// The card's view is the arrival's: at the landing, behind its facing,
    /// at its pitch - at the link's spot where it carries one - and nowhere
    /// in particular in a world that scatters its arrivals.
    #[test]
    fn the_view_behind_the_card_is_the_arrivals() {
        use crate::pds::{DefaultLanding, Fp, Fp2, GeneratorKind};
        let mut map = bevy_symbios_ground::HeightMap::new(33, 33, 2.0);
        map.data_mut().fill(4.0);
        let ground = FinishedHeightMap(map, None);
        let mut record = crate::seeded_defaults::build_room_for_did("");
        record
            .generators
            .retain(|_, g| !matches!(g.kind, GeneratorKind::Water { .. }));
        record.default_landing = Some(DefaultLanding {
            pos: Fp2([5.0, -3.0]),
            y: None,
            yaw_deg: Fp(90.0),
            pitch_deg: Some(Fp(14.0)),
            ..Default::default()
        });
        let view = arrival_view(&of(ALICE), &record, &ground).expect("a landing");
        assert_eq!((view.focus.x, view.focus.z), (5.0, -3.0));
        assert!(view.focus.y > 4.0);
        assert!((view.yaw.expect("a facing") - 90f32.to_radians()).abs() < 1e-5);
        assert!((view.pitch - 14f32.to_radians()).abs() < 1e-6);

        let linked = AheadOf {
            pos: Some(TargetPos {
                x: 2.0,
                y: None,
                z: 7.0,
            }),
            ..of(ALICE)
        };
        let view = arrival_view(&linked, &record, &ground).expect("the link's spot");
        assert_eq!((view.focus.x, view.focus.z), (2.0, 7.0));
        assert_eq!(view.yaw, None);

        record.default_landing = None;
        assert_eq!(arrival_view(&of(ALICE), &record, &ground), None);
    }
}
