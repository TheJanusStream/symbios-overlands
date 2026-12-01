//! The order of a web load's two sign-in one-shots (#1960).
//!
//! On the web the first login-flow frame decides how this load signs in, in
//! two one-shots that share one `Update` tuple in `lib.rs`:
//! `check_wasm_callback` reads an authorization server's `?code=&state=` and
//! spawns the [`CompleteAuthTask`](super::CompleteAuthTask) that exchanges
//! it, and `check_wasm_resume` resumes or offers the session this tab saved
//! before, unless a sign-in is already under way: its guard asks whether a
//! `CompleteAuthTask` exists. Unordered, both could run in one frame with
//! the callback's task still a queued command when the resume's guard
//! looked, so a callback landing in a tab that still held a saved session
//! started both. With a dead refresh token the resume then cleared this
//! tab's saved session, possibly after the fresh sign-in had saved its own;
//! with a live one the session was installed twice and the later install
//! won.
//!
//! [`BootDecision`] puts the callback first, and a callback that starts an
//! exchange spends the resume's one shot, so a callback load never resumes
//! the old session - not after the exchange either, which, had it failed,
//! would sign the tab back in as the old account or clear its saved session
//! over the error. The Retry button re-arms the resume on purpose. Bevy
//! inserts a command flush between ordered systems
//! (`auto_insert_apply_deferred`, on by default), so the resume's guard also
//! sees a task the callback spawned in the same frame. The sets are
//! target-neutral so the native suite can pin the order, although both
//! systems are wasm-only.

use bevy::prelude::*;

/// The two steps of a web load's sign-in decision, in the order they run.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BootDecision {
    /// `check_wasm_callback`: a `?code=` on the URL starts the code exchange.
    Callback,
    /// `check_wasm_resume`: otherwise, resume or offer the tab's saved
    /// session.
    Resume,
}

/// Orders [`BootDecision`]'s steps in `Update`, the callback first.
pub struct BootDecisionOrder;

impl Plugin for BootDecisionOrder {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            (BootDecision::Callback, BootDecision::Resume).chain(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Stands in for the `CompleteAuthTask` the callback spawns.
    #[derive(Component)]
    struct SpawnedTask;

    /// What the resume step saw, one entry per frame it ran.
    #[derive(Resource, Default)]
    struct Seen(Vec<bool>);

    fn spawn_task(mut commands: Commands, mut ran: Local<bool>) {
        if !*ran {
            *ran = true;
            commands.spawn(SpawnedTask);
        }
    }

    fn look_for_task(tasks: Query<(), With<SpawnedTask>>, mut seen: ResMut<Seen>) {
        seen.0.push(!tasks.is_empty());
    }

    /// The resume step sees the task the callback spawned in the same frame.
    /// Without the order the spawn is still a queued command when the resume
    /// looks, whichever of the two runs first, and this reads `[false]`. The
    /// resume's stand-in is added first so insertion order cannot do the
    /// plugin's job.
    #[test]
    fn the_resume_step_sees_a_task_the_callback_spawned_that_frame() {
        let mut app = App::new();
        app.add_plugins(BootDecisionOrder)
            .init_resource::<Seen>()
            .add_systems(Update, look_for_task.in_set(BootDecision::Resume))
            .add_systems(Update, spawn_task.in_set(BootDecision::Callback));
        app.update();
        assert_eq!(app.world().resource::<Seen>().0, vec![true]);
    }

    /// What the native suite cannot run, read from the source: `lib.rs` puts
    /// the two wasm one-shots in their sets and adds the plugin, and the
    /// callback spends the resume's shot when it starts an exchange.
    #[test]
    fn the_web_one_shots_are_wired_into_the_order() {
        let lib = include_str!("../../lib.rs");
        for wiring in [
            "ui::login::check_wasm_callback.in_set(ui::login::BootDecision::Callback)",
            "ui::login::check_wasm_resume.in_set(ui::login::BootDecision::Resume)",
            ".add_plugins(ui::login::BootDecisionOrder)",
        ] {
            assert!(lib.contains(wiring), "lib.rs no longer has `{wiring}`");
        }
        let callback = include_str!("wasm_resume.rs")
            .split_once("pub fn check_wasm_callback(")
            .expect("check_wasm_callback is gone")
            .1
            .split_once("\n}\n")
            .expect("a brace-balanced body")
            .0;
        assert!(
            callback.contains("resume.spent = true"),
            "check_wasm_callback no longer spends the resume when it starts an exchange"
        );
    }
}
