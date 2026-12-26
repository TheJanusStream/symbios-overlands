//! What the far region is painted on: a pane in the opening
//! (`see_through.wesl`).

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use super::window::{Piece, Window};

const SHADER_PATH: &str = "shaders/see_through.wesl";

/// How wide the edge is the picture comes up from: 0 a hard one, 1 as wide as
/// the opening.
const SOFT: f32 = 0.6;

/// The same for a picture that is all there is to see (`see_through.wesl` asks
/// for no less than half of it).
const EVENLY: f32 = 200.0;

/// So much nearer than it is does such a picture count when what one sees
/// through is put in order (m): it is drawn last. See
/// [`PaneMaterial::depth_bias`].
const LAST_OF_ALL: f32 = 1.0e6;

/// An eye nearer to the pane than this (m) has it painted behind the pane.
const CLOSE_M: f32 = 0.35;
/// How far behind (m).
const BEHIND_M: f32 = 0.22;
/// The most the thing painted on may outgrow the opening to fill it from there.
const MOST_WIDER: f32 = 24.0;

#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub struct PaneUniforms {
    pub from_world: Mat4,
    pub piece: Vec4,
    pub picture: Vec4,
    pub size: Vec4,
    pub still: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct PaneMaterial {
    #[uniform(0)]
    pub uniforms: PaneUniforms,
    #[texture(1)]
    #[sampler(2)]
    pub picture: Handle<Image>,
}

impl Material for PaneMaterial {
    fn vertex_shader() -> ShaderRef {
        SHADER_PATH.into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER_PATH.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// A picture that is all there is to see is drawn last, over the clouds
    /// too. They stand over the eye and count as nearer than anything one looks
    /// at, so they came after it and were kept out by its depth: while it
    /// gave way at the landing the sky lost them, and had them back at once
    /// when it was gone. In an opening it stays in its place, or it would be
    /// painted over what burns or blows before it.
    fn depth_bias(&self) -> f32 {
        if self.uniforms.is_over_all() {
            LAST_OF_ALL
        } else {
            0.0
        }
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    /// Only the places of its corners are read, and it is seen from both sides
    /// of a mirrored opening.
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        // What shows is where the pane is, as with a wall: the clouds of this
        // region are drawn after a pane in an opening, wherever they stand.
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(true);
        }
        descriptor.vertex.buffers = vec![
            layout
                .0
                .get_layout(&[Mesh::ATTRIBUTE_POSITION.at_shader_location(0)])?,
        ];
        Ok(())
    }
}

impl PaneUniforms {
    /// The pane of `window` showing `piece`, which fills `filled` of a texture
    /// of `texture` pixels, `shown` of the way up.
    pub fn new(window: &Window, piece: &Piece, filled: UVec2, texture: UVec2, shown: f32) -> Self {
        let near = &window.near;
        let share = filled.as_vec2() / texture.as_vec2();
        let texel = 0.5 / texture.as_vec2();
        Self {
            from_world: Transform::from_translation(near.floor)
                .with_rotation(near.turn)
                .to_matrix()
                .inverse(),
            piece: Vec4::new(piece.low.x, piece.low.y, piece.high.x, piece.high.y),
            picture: Vec4::new(share.x, share.y, shown.clamp(0.0, 1.0), SOFT),
            size: Vec4::new(near.size.x, near.size.y, texel.x, texel.y),
            still: Vec4::new(0.0, 0.0, 1.0, 0.0),
        }
    }

    /// It is all there is to see: this region's air is not before it, and it
    /// goes evenly.
    pub fn over_all(mut self) -> Self {
        self.picture.w = EVENLY;
        self
    }

    /// Whether it is ([`Self::over_all`]).
    fn is_over_all(&self) -> bool {
        self.picture.w >= EVENLY
    }

    /// The picture was drawn once, for an eye at `from` in the pane's own
    /// frame, and shows what is taken to stand `depth` behind the pane.
    pub fn still(mut self, from: Vec3, depth: f32) -> Self {
        self.still = Vec4::new(from.x, from.y, -from.z, depth);
        self
    }
}

/// Where it stands to fill the whole view of an eye at `eye` that is turned
/// `turn`: just past where its lens begins, so that nothing gets before it.
pub fn over_all(eye: Vec3, turn: Quat) -> Transform {
    Transform {
        translation: eye + turn * (Vec3::NEG_Z * 0.15),
        rotation: turn,
        scale: Vec3::splat(4.0),
    }
}

/// Where the thing the picture is painted on stands for an eye at `eye`: a
/// square metre, upright, facing the pane's front. In the pane, but for an eye
/// about to go through it, whose near plane it would stand in front of.
pub fn painted_at(window: &Window, eye: Vec3) -> Transform {
    let near = &window.near;
    let before = -near.to_local(eye).z;
    let (behind, wider) = if before < CLOSE_M {
        // What fills the pane from there; twice that for an eye that stands
        // aside of its middle.
        let wider = (before + BEHIND_M) / before.max(1.0e-3) * 2.0;
        (BEHIND_M, wider.min(MOST_WIDER))
    } else {
        (0.0, 1.0)
    };
    Transform {
        translation: near.to_world(Vec3::new(0.0, near.size.y * 0.5, behind)),
        rotation: near.turn,
        scale: Vec3::new(near.size.x * wider, near.size.y * wider, 1.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_picture_that_is_all_there_is_is_drawn_last() {
        let bias = |uniforms| {
            PaneMaterial {
                uniforms,
                picture: Handle::default(),
            }
            .depth_bias()
        };
        let in_an_opening = PaneUniforms {
            picture: Vec4::new(1.0, 1.0, 1.0, SOFT),
            ..default()
        };
        assert_eq!(bias(in_an_opening), 0.0);
        // More than the gizmos' and the clouds' together, whichever way one looks.
        assert!(bias(in_an_opening.over_all()) > 1.0e5);
    }

    /// The block is written twice, in Rust and in WGSL, and nothing compiles
    /// the shader before a GPU loads it.
    #[test]
    fn the_shader_s_pane_is_the_rust_one() {
        let shader = include_str!("../../../assets/shaders/see_through.wesl");
        let body = shader
            .split_once("struct Pane {")
            .and_then(|(_, rest)| rest.split_once('}'))
            .map(|(body, _)| body)
            .expect("the struct is there");
        let fields: Vec<&str> = body
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with("//"))
            .collect();
        assert_eq!(
            fields,
            [
                "from_world: mat4x4<f32>,",
                "piece: vec4<f32>,",
                "picture: vec4<f32>,",
                "size: vec4<f32>,",
                "still: vec4<f32>,",
            ]
        );
        assert_eq!(PaneUniforms::min_size().get(), 64 + 4 * 16);
    }
}
