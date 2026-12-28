//! Keeps the meshes on the graphics card in the WebGL2 build (#2129).
//!
//! WebGL2 takes a word with every buffer on how it will be used, and wgpu says
//! of each that it changes all the time. A browser that takes the word at its
//! face keeps such a buffer in the computer's own memory, and the card fetches
//! every vertex over the bus in every frame. Meshes rest: of the 300 larger
//! buffers in one of the agents' worlds five were written a second time. Told
//! so, Chromium keeps them on the card, and a frame of such a world took it 1.4
//! to 2.3 ms where it had taken 3.0 to 6.7 (NVIDIA, measured 2026-12-28).
//!
//! It has to be the meshes and nothing else. wgpu says what it says because
//! uniforms called resting were all zeros on some of Intel's graphics
//! (gfx-rs/wgpu#3371). A buffer does not tell what it is for, so the game says
//! when it makes them: the one system of Bevy's that lays meshes is run
//! between two words to the page ([`LAYING`]), as one system, so that no other
//! can make a buffer in between. index.html hears them where it passes the
//! buffer on.
//!
//! The other builds have no such word: WebGPU and the desktop's drivers are
//! told what a buffer is for and place it themselves.

use bevy::ecs::schedule::{ScheduleCleanupPolicy, ScheduleError};
use bevy::prelude::*;
use bevy::render::mesh::RenderMesh;
use bevy::render::mesh::allocator::allocate_and_free_meshes;
use bevy::render::render_asset::prepare_assets;
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};

/// What the page looks at on `window` as it makes a buffer, asserted against
/// it by `the_page_asks_whether_it_is_a_mesh`.
const LAYING: &str = "__overlandsLayingMeshes";

/// Tells the page which buffers are meshes.
pub struct RestingMeshesPlugin;

impl Plugin for RestingMeshesPlugin {
    fn build(&self, app: &mut App) {
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            // As late as this because it initializes the schedule, whose
            // systems want the device.
            render.add_systems(RenderStartup, say_which_are_meshes);
        }
    }
}

fn say_which_are_meshes(world: &mut World) {
    let swapped = world.schedule_scope(Render, lay_between_words);
    if let Err(why) = swapped {
        warn!("the meshes stay where the browser puts them: {why}");
    }
}

/// Puts Bevy's system that lays the meshes between the two words, in its own
/// place in the order of a frame.
fn lay_between_words(world: &mut World, render: &mut Schedule) -> Result<(), ScheduleError> {
    render.remove_systems_in_set(
        allocate_and_free_meshes,
        world,
        ScheduleCleanupPolicy::RemoveSystemsOnly,
    )?;
    render.add_systems(
        allocate_and_free_meshes
            .pipe(|| say(false))
            .run_if(|| {
                say(true);
                true
            })
            .in_set(RenderSystems::PrepareAssets)
            .before(prepare_assets::<RenderMesh>),
    );
    Ok(())
}

fn say(laying: bool) {
    #[cfg(target_arch = "wasm32")]
    {
        // Fails on a frozen `window` alone, and then the meshes stay where
        // they were before all this.
        let _ = js_sys::Reflect::set(&js_sys::global(), &LAYING.into(), &laying.into());
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = laying;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two would lay every mesh twice, none would draw nothing at all.
    #[test]
    fn one_system_lays_the_meshes_before_and_after() {
        let mut world = World::new();
        let mut render = Schedule::new(Render);
        render.add_systems(
            allocate_and_free_meshes
                .in_set(RenderSystems::PrepareAssets)
                .before(prepare_assets::<RenderMesh>),
        );
        // A second time as well: a lost device starts the renderer anew.
        for _ in 0..2 {
            lay_between_words(&mut world, &mut render).expect("a system lays the meshes");
        }
        render.initialize(&mut world).expect("an order");
        let laying: Vec<String> = render
            .systems()
            .expect("initialized")
            .map(|(_, system)| system.name().to_string())
            .filter(|name| name.contains("allocate_and_free_meshes"))
            .collect();
        assert_eq!(laying.len(), 1, "{laying:?}");
        assert!(
            laying[0].contains("Pipe") || laying[0].contains("lay_between_words"),
            "{laying:?}"
        );
    }

    /// The page this crate does not compile: a name changed on one side only
    /// would put every mesh back into the computer's memory without a word.
    #[test]
    fn the_page_asks_whether_it_is_a_mesh() {
        let page = include_str!("../index.html");
        assert!(page.contains(&format!("window.{LAYING} ? this.STATIC_DRAW : usage;")));
        assert!(page.contains("if (renderer === 'webgl2') keepMeshesOnTheCard();"));
    }
}
