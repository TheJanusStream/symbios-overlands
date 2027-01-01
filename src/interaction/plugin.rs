//! Bevy plugin that wires the interaction-framework resources and
//! systems.
//!
//! Producer (Phase 0): [`classify_contacts`] builds
//! [`AvatarContacts`] each frame inside [`ContactProducerSet`].
//!
//! Water-wake consumer: contacts leave trails and rings on the water, and
//! the water draws them -
//!
//! ```text
//!   ContactProducerSet
//!     → leave_wakes        (the trails and rings, from AvatarContacts)
//!     → feed_water_wakes   (those of each water, into its uniforms)
//! ```
//!
//! Everything is gated by [`crate::state::AppState::InGame`] - water
//! surfaces only exist after the world compiler runs, so the pipeline
//! would only churn empty resources during `Login` / `Loading`.

use bevy::prelude::*;

use crate::state::AppState;

use super::classifier::{ContactPersistence, PeerVelocityCache, classify_contacts};
use super::contact::AvatarContacts;
use super::particle_channel::{
    ParticleDispatchState, particle_dispatcher, retire_transient_emitters,
};
use super::recipes::ContactRecipeRegistry;
use super::stains::{WetCarry, setup_stains, update_stains};
use super::wake::{Wakes, forget_wakes, leave_wakes};
use super::water_channel::feed_water_wakes;

/// System set the classifier runs in. Consumers configure their
/// systems `.after(ContactProducerSet)` so they observe the
/// freshly-built [`AvatarContacts`] within the same frame.
#[derive(SystemSet, Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct ContactProducerSet;

/// The contact effects a driven body raises in an app that is not the game -
/// the render tool's `--driver` (#1546): the classifier and the particle
/// bursts it dispatches (a splash on water, the dust a body throws on dry
/// ground), as [`InteractionPlugin`] registers them but without its
/// `InGame` gate, and the wake it leaves in water. Its terrain stains, sounds
/// and audio editor stay out: a render plays nothing. Keep in step with
/// [`InteractionPlugin`].
#[cfg(not(target_arch = "wasm32"))]
pub fn register_headless_contacts(app: &mut App) {
    app.init_resource::<AvatarContacts>()
        .init_resource::<PeerVelocityCache>()
        .init_resource::<ContactPersistence>()
        .init_resource::<ContactRecipeRegistry>()
        .init_resource::<ParticleDispatchState>()
        .init_resource::<Wakes>()
        .add_systems(Update, classify_contacts.in_set(ContactProducerSet))
        .add_systems(
            Update,
            (
                particle_dispatcher.after(ContactProducerSet),
                retire_transient_emitters,
                (leave_wakes, feed_water_wakes)
                    .chain()
                    .after(ContactProducerSet),
            ),
        );
}

pub struct InteractionPlugin;

impl Plugin for InteractionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AvatarContacts>()
            .init_resource::<PeerVelocityCache>()
            .init_resource::<ContactPersistence>()
            .init_resource::<Wakes>()
            .init_resource::<ContactRecipeRegistry>()
            .init_resource::<ParticleDispatchState>()
            .init_resource::<WetCarry>()
            // Allocate the (zeroed) stains image once at startup so the
            // terrain material can bind it as soon as it's built.
            .add_systems(Startup, setup_stains)
            .add_systems(
                Update,
                classify_contacts
                    .in_set(ContactProducerSet)
                    .run_if(in_state(AppState::InGame)),
            )
            // The wakes, after the producer so that they are raised by this
            // frame's contacts, and then handed to the waters.
            .add_systems(
                Update,
                (leave_wakes, feed_water_wakes)
                    .chain()
                    .after(ContactProducerSet)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(OnExit(AppState::InGame), forget_wakes)
            // Particle consumer (Phase 2): dispatch contact→burst after
            // the producer so it sees this frame's contacts, and reclaim
            // finished transient emitters so they don't leak.
            //
            // Stains consumer (Phase 3): stamp/decay/upload the terrain
            // overlay, also after the producer so it sees this frame's
            // terrain contacts.
            .add_systems(
                Update,
                (
                    particle_dispatcher.after(ContactProducerSet),
                    retire_transient_emitters,
                    update_stains.after(ContactProducerSet),
                )
                    .run_if(in_state(AppState::InGame)),
            );

        // PDS-authored consumer channels (#261 decal / #262 audio).
        // Each registers its own resources + systems but stays inert
        // (early-returns, zero cost) until a room authors the matching
        // `ContactEffectKind` recipe - `registry.decals` /
        // `registry.audio` are empty by default - so a room that omits
        // `contact_effects` keeps the particle-only water-wake / stains
        // behaviour unchanged.
        super::decal::build(app);
        super::audio::build(app);

        // Procedural impact channel (#300): generate material-keyed
        // footstep / landing SFX from the dominant splat layer at the
        // contact point. Always-on baseline; ordered after the
        // producer so it sees this frame's Enter samples.
        app.init_resource::<crate::audio_materials::ImpactCooldowns>()
            .add_systems(
                Update,
                crate::audio_materials::play_terrain_impacts
                    .after(ContactProducerSet)
                    .run_if(in_state(AppState::InGame)),
            );

        // Audio editor monitor (#314): the room-admin audio editor's
        // "Audition" button bakes the patch/sequence off-thread and
        // loops it through Bevy's audio. Registering the crate's plugin
        // adds the `MonitorRequest` message + `AudioMonitor` resource
        // and the bake/poll systems; the editor UI writes requests and
        // reads `AudioMonitor::last_samples` for its waveform.
        app.add_plugins(bevy_symbios_audio::ui::AudioEditorPlugin);
    }
}
