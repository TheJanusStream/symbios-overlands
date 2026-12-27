//! The plain solids of a drawing, each in its coat and with nothing of a prim's twist, taper or bend.

use crate::pds::PrimCommon;
use crate::pds::generator::GeneratorKind;
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::types::{Fp, Fp3};

pub fn cuboid(size: [f32; 3], material: SovereignMaterialSettings) -> GeneratorKind {
    GeneratorKind::Cuboid {
        size: Fp3(size),
        common: PrimCommon::with_material(material),
    }
}

pub fn sphere(radius: f32, resolution: u32, material: SovereignMaterialSettings) -> GeneratorKind {
    GeneratorKind::Sphere {
        radius: Fp(radius),
        resolution,
        common: PrimCommon::with_material(material),
    }
}

pub fn cylinder(
    radius: f32,
    height: f32,
    resolution: u32,
    material: SovereignMaterialSettings,
) -> GeneratorKind {
    GeneratorKind::Cylinder {
        radius: Fp(radius),
        height: Fp(height),
        resolution,
        common: PrimCommon::with_material(material),
    }
}
