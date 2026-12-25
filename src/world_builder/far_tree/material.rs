//! The material a grown thing seen from far off is drawn with (#2090): a
//! plain [`StandardMaterial`] with the thing's picture on it, and the
//! shader that shows one card's picture at a time (`far_tree.wesl`).

use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

const SHADER_PATH: &str = "shaders/far_tree.wesl";

/// The block `far_tree.wesl` reads as `FarTree`: 16 bytes, which WebGL2
/// wants a multiple of.
#[derive(Debug, Clone, Copy, Default, PartialEq, ShaderType)]
pub struct FarTreeUniforms {
    /// Where it begins to show, and where it is whole (m from the camera).
    pub fade_from: f32,
    pub fade_to: f32,
    /// How far off its card the farthest leaf stood (m).
    pub reach: f32,
    pub _pad: f32,
}

/// The far tree's half of its material: the uniform block at binding 100.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct FarTreeExtension {
    #[uniform(100)]
    pub uniforms: FarTreeUniforms,
}

impl MaterialExtension for FarTreeExtension {
    fn fragment_shader() -> ShaderRef {
        SHADER_PATH.into()
    }

    /// The camera's depth prepass and every shadow map: a pixel one pass
    /// leaves out, every pass must.
    fn prepass_fragment_shader() -> ShaderRef {
        SHADER_PATH.into()
    }
}

/// The whole material.
pub type FarTreeMaterial = ExtendedMaterial<StandardMaterial, FarTreeExtension>;

#[cfg(test)]
mod tests {
    use super::*;

    const SHADER: &str = include_str!("../../../assets/shaders/far_tree.wesl");

    /// The block is written twice, in Rust and in WGSL, and nothing compiles
    /// the shader before a GPU loads it.
    #[test]
    fn the_shader_s_block_is_the_rust_one() {
        let start = SHADER.find("struct FarTree {").expect("declared");
        let body = &SHADER[start..start + SHADER[start..].find('}').expect("closed")];
        let fields: Vec<&str> = body
            .lines()
            .map(str::trim)
            .filter(|line| !line.starts_with("//"))
            .filter_map(|line| line.strip_suffix(": f32,"))
            .collect();
        assert_eq!(fields, ["fade_from", "fade_to", "reach", "_pad"]);
        assert_eq!(FarTreeUniforms::min_size().get(), 16);
    }
}
