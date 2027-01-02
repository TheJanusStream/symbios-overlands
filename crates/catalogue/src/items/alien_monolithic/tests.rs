//! What every piece of the black glass site keeps, checked over the whole
//! kit at once.

use super::*;
use crate::items::overhaul::{RedrawnSet, redrawn_set_tests};

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &black_monolith::BlackMonolith,
        &glyph_arch::GlyphArch,
        &levitating_platform::LevitatingPlatform,
        &light_pylon::LightPylon,
        &obelisk_ring::ObeliskRing,
        &gateway::AlienMonolithicGateway,
        &monument::AlienMonolithicMonument,
        &still_chamber::StillChamber,
        &broken_monolith::BrokenMonolith,
        &dead_pylon::DeadPylon,
        &energy_node::EnergyNode,
        &floating_cube::FloatingCube,
        &glyph_stone::GlyphStone,
        &light_disc::LightDisc,
        &monolith_shard::MonolithShard,
        &glyph_rubble::GlyphRubble,
    ],
    reaching: &[],
    // What hangs is the theme's one idea: each of these was cut from the piece
    // under it, or is the light it hangs on.
    floating: &[
        ("black_monolith", &[&[42], &[43]]),      // the slab, its ball
        ("glyph_arch", &[&[20]]),                 // the block and its drum
        ("levitating_platform", &[&[12], &[13]]), // the lens, the steps
        ("light_pylon", &[&[11], &[12]]),         // the star, its ring
        ("obelisk_ring", &[&[1]]),                // the star of the sphere
        (
            "alien_monolithic_gateway", // a star between each claw and its image
            &[&[31], &[32], &[33], &[34]],
        ),
        ("alien_monolithic_monument", &[&[32], &[33]]), // the claws' stars
        ("energy_node", &[&[9], &[10], &[11]]),         // the star, its rings
        ("floating_cube", &[&[23], &[24]]),             // the cube, its core
        ("light_disc", &[&[39], &[40], &[41], &[42]]),  // the rings, the star
    ],
};
redrawn_set_tests!(SET);
