//! Rock as the GPU takes it: flat-sided pieces in the ground's own material.
//! What tells them from the ground to `splat.wesl` is that they carry both of
//! a mesh's extra attributes: their layers' shares as vertex colours, as the
//! far land does, and a second UV, as a tunnel's walls do - here how much of
//! the sky they see (x) and how light their stone is (y).

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{
    AttributeQuantization, Indices, MeshAttributeCompressionFlags, MeshCompressionArgs,
    PrimitiveTopology,
};
use bevy::prelude::*;

/// A corner of a piece of rock.
#[derive(Clone, Copy, Debug)]
pub(super) struct Corner {
    pub at: Vec3,
    /// The shares of the ground's layers, 1 together at most: the rest is
    /// what the ground there is painted in.
    pub paint: [f32; 4],
    /// How much of the sky it sees, 0 to 1.
    pub sky: f32,
    /// What the weather has worn off the edge here turns its light towards:
    /// added to the way the piece faces.
    pub worn: Vec3,
}

/// Pieces of rock, as they are laid.
#[derive(Default)]
pub(super) struct Rock {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    paint: Vec<[f32; 4]>,
    stone: Vec<[f32; 2]>,
    indices: Vec<u32>,
    /// How many corners it may have.
    most: usize,
}

impl Rock {
    /// None yet, and never more than `most` corners.
    pub(super) fn up_to(most: usize) -> Self {
        Self { most, ..default() }
    }

    /// Whether it has come to more than it may: then it is none at all, and
    /// nobody need go on with it.
    pub(super) fn is_too_much(&self) -> bool {
        self.positions.len() > self.most
    }

    /// Lay a flat piece, worn at its corners as they say, its corners round it against the clock as seen from
    /// outside, and how light its stone is, -1 to 1.
    pub(super) fn piece(&mut self, corners: &[Corner], tone: f32) {
        // Twice its area, and the way it faces.
        let area: Vec3 = (1..corners.len().max(2) - 1)
            .map(|k| (corners[k].at - corners[0].at).cross(corners[k + 1].at - corners[0].at))
            .sum();
        // Nothing to see, and nothing to take a direction from.
        if area.length_squared() < 1.0e-7 || self.is_too_much() {
            return;
        }
        let first = self.positions.len() as u32;
        self.positions.extend(corners.iter().map(|c| c.at));
        let faces = area.normalize();
        self.normals
            .extend(corners.iter().map(|c| (faces + c.worn).normalize_or(faces)));
        self.paint.extend(corners.iter().map(|c| c.paint));
        let light = (0.5 + 0.5 * tone).clamp(0.0, 1.0);
        self.stone.extend(corners.iter().map(|c| [c.sky, light]));
        for k in 1..corners.len() as u32 - 1 {
            self.indices.extend([first, first + k, first + k + 1]);
        }
    }

    #[cfg(test)]
    pub(super) fn triangles(&self) -> usize {
        self.indices.len() / 3
    }

    /// The mesh, on a land of half side `half`; `None` of no rock, and of too
    /// much. No CPU
    /// copy is kept, as none is of the ground's: a click on a cliff is a
    /// click on the ground. Less than half the size it would have with every
    /// attribute in whole floats; a position stays whole, or the pieces of
    /// two chunks would not meet.
    pub(super) fn mesh(self, half: f32) -> Option<Mesh> {
        if self.indices.is_empty() || self.is_too_much() {
            return None;
        }
        let uvs: Vec<[f32; 2]> = self
            .positions
            .iter()
            .map(|p| [(p.x + half) / (2.0 * half), (p.z + half) / (2.0 * half)])
            .collect();
        let tangents: Vec<[f32; 4]> = self
            .normals
            .iter()
            .map(|n| {
                let t = (Vec3::X - *n * n.x).normalize_or(Vec3::Z);
                [t.x, t.y, t.z, 1.0]
            })
            .collect();
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.stone)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.paint)
        .with_inserted_indices(Indices::U32(self.indices));
        let small = MeshCompressionArgs {
            compress_indices: true,
            quantize_attributes: vec![(Mesh::ATTRIBUTE_COLOR.id, AttributeQuantization::Unorm8)]
                .into(),
            compress_attributes: MeshAttributeCompressionFlags::COMPRESS_NORMAL
                | MeshAttributeCompressionFlags::COMPRESS_TANGENT
                | MeshAttributeCompressionFlags::COMPRESS_UV0
                | MeshAttributeCompressionFlags::COMPRESS_UV1,
        };
        // What will not be made smaller stays as it is, and draws the same.
        if let Err(errors) = mesh.compress_mesh(&small) {
            warn!("the rock's mesh keeps its size: {errors:?}");
        }
        Some(mesh)
    }

    /// The edges round each piece, the way they run.
    #[cfg(test)]
    pub(super) fn rims(&self) -> Vec<[Vec3; 2]> {
        let mut rims = Vec::new();
        let triangles = self.indices.as_chunks::<3>().0;
        for piece in triangles.chunk_by(|a, b| a[0] == b[0]) {
            let first = piece[0][0];
            let last = piece[piece.len() - 1][2];
            for i in first..=last {
                let next = if i == last { first } else { i + 1 };
                rims.push([i, next].map(|i| self.positions[i as usize]));
            }
        }
        rims
    }

    #[cfg(test)]
    pub(super) fn corners(&self) -> &[Vec3] {
        &self.positions
    }
}
