//! What a camera without a window draws into, for the tools at a desk.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};

/// An off-screen colour target a camera renders into and a [`Readback`](bevy::render::gpu_readback::Readback) can
/// copy out: sRGB RGBA8, a flat blue until the first frame lands. A width
/// that is a multiple of 64 reads back with no row padding. The render
/// tool's sheets and the agent's snapshots (#1420) shoot into it.
pub fn new_target((width, height): (u32, u32)) -> Image {
    let mut image = Image::new_fill(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[133, 140, 178, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.usage =
        TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC | TextureUsages::TEXTURE_BINDING;
    image
}
