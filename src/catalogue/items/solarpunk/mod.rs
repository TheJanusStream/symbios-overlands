//! Solarpunk-theme catalogue structures: the greenhouse that became a town
//! (redrawn for #972).
//!
//! Art nouveau grown out of laminated timber: ribs of ash and honey-coloured
//! larch that branch like leaves, petals of coloured glass that are solar
//! cells, bands of broken tiles, and real planting wherever a hand reaches.
//! Two prosperity registers share it: the established kit ([`SOLAR_BAND`]) -
//! biodome, pavilion, wind turbine, vertical farm, tidal station and their
//! furniture - and the grassroots one ([`SOLAR_POOR`]) - a cob roundhouse, a
//! poly tunnel, a compost heap.
//!
//! - [`coats`]: every finish, and the four glasses. The glass gives back at
//!   night what it took in by day; it and a few lamps are all that glows.
//! - [`plants`]: the garden, an L-system each kind of plant grows from in a
//!   form of its own (`garden.lsys`) - never a green lump.
//! - [`joinery`]: ribs, whorls, curls and nets of laminated timber.
//! - [`street_petal`]: what the five street buildings share.
//! - [`fx`]: the air, the bees and the birdsong.
//!
//! The theme's fresh-green accent lives in
//! [`crate::seeded_defaults::room::accent`].

pub mod beehive;
pub mod biodome;
pub mod gateway;
pub mod green_pavilion;
pub mod monument;
pub mod solar_lamp;
pub mod solar_panel;
pub mod street_block;
pub mod street_detached;
pub mod street_hall;
pub mod street_house;
pub mod street_low;
pub(super) mod street_petal;
pub mod tidal_station;
pub mod veggie_planter;
pub mod vertical_farm;
pub mod water_channel;
pub mod wind_turbine;
// Poor (grassroots) variants - the prosperity-Poor end of the theme.
pub mod cob_roundhouse;
pub mod compost_heap;
pub mod poly_tunnel;

pub mod fx;

pub(super) mod coats;
pub(super) mod joinery;
pub(super) mod plants;

use crate::catalogue::items::util::{id_quat, prim_scaled, sphere};
use crate::pds::{Fp, Fp3, Generator, SovereignMaterialSettings, SovereignTextureConfig};
use crate::seeded_defaults::{ProsperityBand, ProsperityTier};

/// Shared prosperity band for the established eco-quarter - glass domes and
/// clean energy read as a Modest-to-Rich community. The poor end of the theme
/// is the separate grassroots kit ([`cob_roundhouse`], …), tagged `Poor`, so
/// a destitute solarpunk room grows the makeshift commune instead.
pub(super) const SOLAR_BAND: ProsperityBand =
    ProsperityBand::range(ProsperityTier::Modest, ProsperityTier::Rich);

/// Prosperity band for the grassroots kit - the destitute end of the theme,
/// never picked for a modest or affluent solarpunk room.
pub(super) const SOLAR_POOR: ProsperityBand = ProsperityBand::only(ProsperityTier::Poor);

/// Matte greenery with no procedural texture: the farm theme borrows it (its
/// greenhouse and its scarecrow), as it does [`crop_tufts`].
pub(super) fn foliage(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.95),
        metallic: Fp(0.0),
        // No texture, so `uv_scale` is inert - pinned at 1.0 so it does not
        // read as a stale pre-#936 repeat count.
        uv_scale: Fp(1.0),
        texture: SovereignTextureConfig::None,
        ..Default::default()
    }
}

/// A planted bed of leafy crop tufts - rounded foliage clumps in a grid, the
/// green that turns a flat painted slab into rows of growing greens. Each
/// clump is a flattened low-poly dome; sizes and offsets vary by index for an
/// organic, hand-planted look (a deterministic jitter, no RNG - so the
/// sanitiser round-trip stays stable). `center` is the soil-top centre,
/// `span` the bed `[x, z]` extent the clumps fill, `h` the nominal clump
/// height. Returns the clumps for an [`assemble`](crate::catalogue::items::util::assemble)
/// list - the solarpunk green signature, reused on every planter and terrace.
pub(super) fn crop_tufts(
    center: [f32; 3],
    span: [f32; 2],
    cols: u32,
    rows: u32,
    h: f32,
    mat: SovereignMaterialSettings,
) -> Vec<Generator> {
    let mut v = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            let fc = if cols > 1 {
                c as f32 / (cols - 1) as f32 - 0.5
            } else {
                0.0
            };
            let fr = if rows > 1 {
                r as f32 / (rows - 1) as f32 - 0.5
            } else {
                0.0
            };
            // Deterministic per-clump jitter from the cell index.
            let k = (r * 7 + c * 13) % 5;
            let j = (r * 5 + c * 11) % 7;
            let s = 0.74 + k as f32 * 0.08; // size factor 0.74..1.06
            let clump_r = h * 0.55 * s;
            let wob = (j as f32 / 7.0 - 0.5) * h * 0.35; // small XZ wobble
            let x = center[0] + fc * span[0] + wob;
            let z = center[2] + fr * span[1] - wob;
            v.push(prim_scaled(
                sphere(clump_r, 5, mat.clone()),
                [x, center[1] + clump_r * 0.5, z],
                id_quat(),
                [1.0, 0.82, 1.0],
            ));
        }
    }
    v
}

/// The green of a crop.
pub(super) const CROP_GREEN: [f32; 3] = [0.40, 0.56, 0.24];

#[cfg(test)]
mod tests;
