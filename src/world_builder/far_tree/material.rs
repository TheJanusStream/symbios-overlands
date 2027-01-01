//! The material a grown thing seen from far off is drawn with (#2090): a
//! plain [`StandardMaterial`] with the thing's picture on it, and the
//! shader that shows one card's picture at a time (`far_tree.wesl`).

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

const SHADER_PATH: &str = "shaders/far_tree.wesl";

/// The block `far_tree.wesl` reads as `FarTree`: 16 bytes, which WebGL2
/// wants a multiple of.
#[derive(Debug, Clone, Copy, Default, PartialEq, ShaderType)]
pub struct FarTreeUniforms {
    /// How far off its card the farthest leaf stood (m).
    pub reach: f32,
    pub _pad0: f32,
    pub _pad1: f32,
    pub _pad2: f32,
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

    /// Where its near tree hands over to it (#2168) this shader knows of
    /// itself, in every pass.
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        crate::fade::specialize_knowing(descriptor, key.mesh_key);
        Ok(())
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
        assert_eq!(fields, ["reach", "_pad0", "_pad1", "_pad2"]);
        assert_eq!(FarTreeUniforms::min_size().get(), 16);
    }
}
