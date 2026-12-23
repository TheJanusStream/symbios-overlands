//! Glyph arch - an Alien-Monolithic secondary that leads a site. One wall of
//! black glass whose door has been lifted straight up out of it: the two
//! jambs stand, and the block between them hangs overhead, half as high
//! again as they are, breathing slowly in its slot. Its underside is cut to a
//! round arch, and the half drum that was cut out of it hangs over its head.
//! The front of the block is blank between the writing on the jambs, the back
//! is written between blank ones, and the site's sign lies in the floor.
//! Every light on it is trim the ruin pass can darken.

use crate::catalogue::items::fx::light::{Lamp, lit_at};
use crate::catalogue::items::util::{
    attach, bind, cylinder_tapered, footing, glow, nest, prim, quat_x, with_cut,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Generator, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

use super::cuts::{
    Ink, airy, breathing, cut_block, hollow, hollow_ends, inks, leaves, mirror, satin, seam,
    upright_ring, written_pool,
};
use super::relic::{WHOLE, polished, ring};
use super::{ENERGY_BLUE, GLYPH_CYAN, fx};

pub struct GlyphArch;

impl CatalogueEntry for GlyphArch {
    fn slug(&self) -> &'static str {
        "glyph_arch"
    }
    fn name(&self) -> &'static str {
        "Glyph Arch"
    }
    fn description(&self) -> &'static str {
        "A wall of black glass with its door lifted clean out of it: the block hangs overhead, light in its joints."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienMonolithic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MONOLITH_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The jambs: their inner and outer faces, and their height.
const JAMB: [f32; 2] = [1.45, 2.80];
const JAMB_Y: f32 = 6.40;
/// The wall's depth, and the joint between its two halves.
const DEEP: f32 = 1.30;
const JOINT: f32 = 0.08;
/// The floor under the arch.
const FLOOR: f32 = 0.30;
/// The block that hangs between the jambs: half its width, its foot - the
/// middle of its round cut - and its head.
const BLOCK: f32 = 1.36;
const SPRING: f32 = 3.25;
const CROWN: f32 = 8.55;
/// The round cut under it, and the half drum over it.
const ARCH: f32 = 1.03;
const DRUM: f32 = 0.99;

/// Half a drum on its flat side, from the front to the back of the wall.
fn half_drum(radius: f32, deep: f32, y: f32, z: f32, coat: SovereignMaterialSettings) -> Generator {
    let kind = with_cut(
        cylinder_tapered(radius, deep, 40, 0.0, coat),
        [0.0, 0.5],
        WHOLE,
        0.0,
    );
    prim(kind, [0.0, y, z], quat_x(-std::f32::consts::FRAC_PI_2))
}

/// The block lifted out of the wall, what it was cut for over it.
fn block() -> Generator {
    let leaf = (DEEP - JOINT) * 0.5;
    let z = (JOINT + leaf) * 0.5;
    let low = [-BLOCK, SPRING + hollow_ends(ARCH), -DEEP * 0.5];
    let high = [BLOCK, CROWN, DEEP * 0.5];
    let mut parts = leaves(low, high, JOINT, 0.10, &mirror());
    for z in [-z, z] {
        let at = [0.0, SPRING, z];
        parts.extend(hollow(at, ARCH, BLOCK, leaf, -1.0, &mirror()));
    }
    let hub = parts.remove(0);
    let mut light = Ink::default();
    for side in [-1.0, 1.0] {
        light.stroke(
            [side * (BLOCK - 0.05), (SPRING + CROWN) * 0.5, 0.0],
            [0.06, CROWN - SPRING - 0.04, JOINT + 0.004],
        );
    }
    light.stroke(
        [0.0, CROWN - 0.05, 0.0],
        [BLOCK * 2.0 - 0.16, 0.06, JOINT + 0.004],
    );
    parts.push(light.dry([seam(), seam()]));
    // A hair of light round the cut on both faces, and the writing that runs
    // down the jambs' front runs down the block's back.
    for z in [-1.0, 1.0] {
        parts.push(upright_ring(
            ARCH + 0.17,
            0.016,
            [0.012, 0.488],
            [0.0, SPRING, z * (DEEP * 0.5 + 0.017)],
            glow(GLYPH_CYAN, 2.4),
        ));
    }
    let mut writing = Ink::default();
    writing.lines([0.0, 8.05, DEEP * 0.5], [1.0, 0.0], 13, 2.7, |_| 1.02);
    parts.push(writing.dry(inks()));
    let over = CROWN + 0.34;
    parts.extend([
        breathing(
            half_drum(DRUM, leaf, over, -z, polished()),
            0.04,
            14.0,
            60.0,
        ),
        breathing(half_drum(DRUM, leaf, over, z, polished()), 0.04, 14.0, 60.0),
        breathing(
            half_drum(DRUM - 0.035, JOINT + 0.01, over + 0.012, 0.0, seam()),
            0.04,
            14.0,
            60.0,
        ),
    ]);
    breathing(airy(nest(hub, bind(parts))), 0.05, 14.0, 0.0)
}

fn build_tree() -> Generator {
    let mut parts = Vec::new();
    let mut light = Ink::default();
    let mut writing = Ink::default();
    let face = DEEP * 0.5;
    for side in [-1.0, 1.0] {
        let [near, far] = JAMB.map(|x| x * side);
        let low = [near.min(far), FLOOR - 0.03, -face];
        let high = [near.max(far), JAMB_Y, face];
        parts.extend(leaves(low, high, JOINT, 0.06, &mirror()));
        light.joint(low, high, JOINT);
        // The two rails the block rode up on.
        for z in [-0.36, 0.36] {
            light.stroke(
                [near, (JAMB_Y + FLOOR) * 0.5, z],
                [0.03, JAMB_Y - FLOOR - 0.5, 0.035],
            );
        }
        let middle = (near + far) * 0.5;
        writing.lines([middle, 5.75, -face], [-1.0, 0.0], 17, 2.7, |_| 0.58);
    }
    parts.push(light.dry([seam(), seam()]));
    parts.push(writing.dry(inks()));
    parts.extend(written_pool(1.12, 0.020, [0.0, FLOOR + 0.03, 0.0]));
    parts.push(lit_at(
        ring(
            1.36,
            0.022,
            WHOLE,
            [0.0, FLOOR + 0.01, 0.0],
            glow(ENERGY_BLUE, 2.4),
        ),
        Lamp::Bulb { over: 1.9 },
        [0.0, 2.1, 0.0],
    ));
    parts.push(block());
    let floor = cut_block([-3.05, 0.0, -1.55], [3.05, FLOOR, 1.55], 0.10, satin());
    let mut root = nest(floor, bind(parts));
    root.audio = fx::monolith_hum();
    attach(&mut root, footing(6.1, 3.1, [0.0, 0.0], 5.0));
    root
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The block hangs clear of the jambs, and high enough to walk under.
    #[test]
    fn the_door_is_open() {
        assert!((0.05..0.15).contains(&(JAMB[0] - BLOCK)));
        const { assert!(SPRING - FLOOR > 2.6) };
    }
}
