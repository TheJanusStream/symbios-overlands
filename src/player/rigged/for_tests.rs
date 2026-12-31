//! A body built and landed by hand, for the tests of this module and for the
//! drawing tool's, which holds its own body against the game's.

use bevy::ecs::system::RunSystemOnce;
use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use bevy_symbios_avatar::AvatarBody as BuiltBody;

use super::*;
use crate::pds::AvatarRecord;
use crate::state::{LiveAvatarRecord, LocalPlayer};

/// The body the game stands under a chassis for `record`, and where its root
/// hangs there.
///
/// It is the game's own kick and its own landing, with the job the kick
/// dispatches - `rigged_build_job` for the record and atlas it chose - run on
/// this thread in between, not waited for on the shared pool (#1501, see
/// [`land_finished_build`]). What that leaves unwatched is the one line in
/// `kick_rigged_builds` that hands `offload` that job.
pub fn stood_by_the_game(record: AvatarRecord) -> (Transform, symbios_avatar::Avatar) {
    let mut app = test_app();
    app.insert_resource(LiveAvatarRecord(record));
    let chassis = app
        .world_mut()
        .spawn((
            LocalPlayer,
            Transform::default(),
            GlobalTransform::default(),
        ))
        .id();
    app.world_mut()
        .run_system_once(kick_rigged_builds)
        .expect("runs");
    let kicked = app
        .world_mut()
        .entity_mut(chassis)
        .take::<RiggedBuild>()
        .expect("the game kicked a build for the record");
    // Cancelled before the build it would duplicate, so a copy still queued on
    // the shared pool never takes its worker from a neighbouring test.
    drop(kicked.task);
    let built =
        crate::player::visuals::rigged_build_job(&kicked.target, kicked.atlas, kicked.hat).run();
    app.world_mut().entity_mut(chassis).insert(RiggedBuild {
        task: finished(built),
        ..kicked
    });
    land_finished_build(&mut app, chassis);
    app.update();
    let mut roots = app
        .world_mut()
        .query_filtered::<(Entity, &Transform, &ChildOf), With<RiggedRoot>>();
    let (body, root) = roots
        .iter(app.world())
        .find(|(_, _, child_of)| child_of.parent() == chassis)
        .map(|(body, root, _)| (body, *root))
        .expect("the game stood a body under the chassis");
    let built = app.world_mut().entity_mut(body).take::<BuiltBody>();
    let body = built.expect("the root carries the body").avatar;
    let body = std::sync::Arc::into_inner(body).expect("nothing else is drawn from it");
    (root, body)
}

/// A minimal world carrying every store the spawn path touches - the
/// same skeleton `tests/freeze_rigid_body.rs` builds.
pub(super) fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()));
    app.init_asset::<Mesh>();
    app.init_asset::<StandardMaterial>();
    app.init_asset::<crate::weathered::WeatheredMaterial>();
    app.init_asset::<Image>();
    app.init_asset::<SkinnedMeshInverseBindposes>();
    app.add_message::<crate::player::emote::EmoteRequest>();
    // The editor's hold, mirrored out of the UI layer (#1158). Default
    // is "nothing held", which is the state every test that does not
    // deliberately set one wants; the two that do overwrite it.
    app.init_resource::<crate::player::RigHold>();
    app
}

/// How long the handover pool may take to *schedule* one of [`finished`]'s
/// futures. A budget in seconds, not passes (#1295): the old landing loop's
/// bound was 2,000 passes with a `yield_now` between them, which reads as
/// generous and was about ten milliseconds. An iteration count is a time
/// budget whose unit is "how fast this machine spins the loop", so it shrinks
/// on exactly the machine that needs it, and `yield_now` only lends the core
/// to the worker on a machine with no spare core to lend.
const HANDOVER_BUDGET: std::time::Duration = std::time::Duration::from_secs(30);

/// The pool [`finished`] hands its tasks over from: one thread, owned by this
/// module, running nothing but those futures - each of which only returns a
/// result its caller already has.
///
/// Deliberately NOT the global `AsyncComputeTaskPool` (#1295). Under one
/// `cargo test` process - CI's shape, and the second gate in CLAUDE.md - that
/// pool is shared with every real build the neighbouring tests kick, and
/// Bevy's default policy sizes it at a quarter of the cores clamped to
/// `1..=4`: **one worker** on a four-vCPU runner, four on this machine. A
/// trivial future queued behind two real builds on a runner that runs the
/// suite 28x slower waits tens of seconds. It passed on every machine that
/// had an idle worker and failed on the one that had none - which nextest can
/// never show, because it gives each test its own process and therefore its
/// own pool. Reproduced here in 0.01 s by parking one two-second job ahead of
/// a doomed future on a one-worker pool.
fn handover_pool() -> &'static bevy::tasks::TaskPool {
    static POOL: std::sync::OnceLock<bevy::tasks::TaskPool> = std::sync::OnceLock::new();
    POOL.get_or_init(|| {
        bevy::tasks::TaskPoolBuilder::new()
            .num_threads(1)
            .thread_name("rigged-handover".into())
            .build()
    })
}

/// A build task that has already finished with `result`.
///
/// Handed over **finished**: the thing under test is what `land_rigged_builds`
/// does with a result, not whether an executor got round to producing one, so
/// the wait for the worker lives here, against its own idle pool, bounded by
/// the clock (the same shape as `ui::editable`'s `give_up_at` wait, and as
/// `network::peer_cache`'s tests' own `finished`). A real body is built by the
/// caller, on its own thread, before it gets here: the pool only ever hands a
/// result back, so no doomed future can queue behind a build on it.
pub(super) fn finished(
    result: crate::offload::GenResult,
) -> bevy::tasks::Task<crate::offload::GenResult> {
    let task = handover_pool().spawn(async move { result });
    let give_up_at = std::time::Instant::now() + HANDOVER_BUDGET;
    while !task.is_finished() {
        assert!(
            std::time::Instant::now() < give_up_at,
            "a finished build's future never ran on its own idle thread within {HANDOVER_BUDGET:?}"
        );
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    task
}

/// Land a build whose task has already finished: one `land_rigged_builds`
/// pass, which is all a finished task ever needs.
///
/// The finish is asserted rather than waited for (#1501). This helper used to
/// loop for up to 30 s "for any caller landing a task still in flight", and
/// the one caller that took up the offer - the render tool's parity test -
/// waited that long for a real full-atlas build on the shared
/// `AsyncComputeTaskPool`. Unoptimised, as CI's bare `cargo test` compiles
/// it, one such build is about 12 s here on an idle machine, and the runner
/// queues it on its one shared worker behind the neighbouring tests' builds:
/// green on every machine but that one. A task still in flight now fails
/// here on the first run anywhere; build the result on the test's thread and
/// hand it over through [`finished`].
pub(super) fn land_finished_build(app: &mut App, chassis: Entity) {
    let build = app
        .world()
        .get::<RiggedBuild>(chassis)
        .expect("a build to land");
    assert!(
        build.task.is_finished(),
        "hand over a finished build (see `finished`), never one still queued on the shared pool"
    );
    app.world_mut()
        .run_system_once(land_rigged_builds)
        .expect("runs");
    assert!(
        app.world().get::<RiggedBuild>(chassis).is_none(),
        "a finished build was not taken off its chassis"
    );
}
