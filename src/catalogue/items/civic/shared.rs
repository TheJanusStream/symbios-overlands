//! The finishes and colours that the market stall and the emitters of
//! [`super::fx`] are made of, and the marble another kit borrows
//! (`family_monuments::trophy`). The redrawn pieces (#972) are finished in
//! [`super::coats`].

use crate::catalogue::items::util::{ageing, tile, tiles_per_metre};
use crate::pds::{
    Fp, Fp3, Fp64, SovereignFabricConfig, SovereignMarbleConfig, SovereignMaterialSettings,
    SovereignTextureConfig,
};

/// Cloth - awnings, sacking. A woven weave
/// with a darker weft so a banner reads as fabric, not a coloured slab.
pub(super) fn cloth(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.95),
        metallic: Fp(0.0),
        uv_scale: tiles_per_metre(tile::FABRIC_THREAD * 18.0),
        texture: SovereignTextureConfig::Fabric(SovereignFabricConfig {
            color_warp: Fp3(color),
            color_weft: Fp3(crate::catalogue::items::util::tint(
                color,
                [0.72, 0.72, 0.72],
            )),
            thread_count: Fp64(18.0),
            fuzz: Fp64(0.4),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Polished marble - the prosperity-Rich basin / plinth finish, veined.
pub(in crate::catalogue::items) fn marble(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.22),
        metallic: Fp(0.0),
        uv_scale: tiles_per_metre(tile::MARBLE),
        texture: SovereignTextureConfig::Marble(SovereignMarbleConfig {
            color_base: Fp3(color),
            color_vein: Fp3(crate::catalogue::items::util::tint(
                color,
                [0.6, 0.58, 0.56],
            )),
            vein_frequency: Fp64(3.0),
            scale: Fp64(2.5),
            weathering: ageing::stained(0x24, 0.4),
            ..Default::default()
        }),
        ..Default::default()
    }
}

pub(super) const WATER_BLUE: [f32; 3] = [0.30, 0.62, 0.82];

/// Deep-saturated firelight - a broad cone at high strength blooms near-white,
/// so the colour carries the heat and the strength stays moderate.
pub(super) const FIRE: [f32; 3] = [1.0, 0.42, 0.08];

/// Warm lamplight - deep amber so a lit housing reads incandescent rather
/// than washing to a pale near-white box.
pub(super) const LANTERN_WARM: [f32; 3] = [1.0, 0.74, 0.36];
