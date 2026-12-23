//! Solarpunk owner monument (#968): the room owner's portrait held between
//! two ribs of ash that part from one foot and meet again over it, as the
//! veins of a leaf do. Behind them stands a fan of coloured solar glass, and
//! at their foot a long tub in flower. A bell of a lamp hangs from the tip.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    assemble, bind, blade, carried, drum, firm, footing, glow, limb, pfp_panel, quat_x, quat_z,
    slab, strut, thrown, tipped, turns, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{CORAL, Coat, Glass, LAMPLIGHT, TURQUOISE};
use super::joinery::tub;
use super::plants::{Garden, Plant, outward};

/// The portrait: its side, its middle's height, its face.
const PANEL: f32 = 1.8;
const PANEL_Y: f32 = 3.05;
const FACE: f32 = -0.21;
/// The tub's rim.
const RIM: f32 = 0.98;

pub struct SolarpunkMonument;

impl CatalogueEntry for SolarpunkMonument {
    fn slug(&self) -> &'static str {
        "solarpunk_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Living Frame"
    }
    fn description(&self) -> &'static str {
        "The room owner's portrait in a leaf of bent ash, a fan of solar glass behind it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Solarpunk]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.7,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

fn build_tree(did: &str) -> Generator {
    let mut parts = vec![firm(worn(
        [3.6, 0.30, 1.6],
        0.06,
        [0.0, 0.15, 0.0],
        Coat::Mosaic(TURQUOISE),
    ))];
    parts.push(footing(3.5, 1.5, [0.0, 0.0], 2.7));
    parts.push(firm(tub(
        &[
            (0.0, 0.0),
            (0.50, 0.0),
            (0.66, 0.30),
            (0.70, 0.62),
            (0.74, 0.70),
            (0.62, 0.71),
            (0.60, 0.60),
            (0.0, 0.60),
        ],
        2.15,
        36,
        [0.0, 0.28, 0.0],
        Coat::Boards,
    )));
    parts.push(tub(
        &[(0.60, 0.22), (0.665, 0.22), (0.705, 0.48), (0.60, 0.48)],
        2.15,
        36,
        [0.0, 0.28, 0.0],
        Coat::Mosaic(CORAL),
    ));
    parts.push(tub(
        &[(0.0, 0.55), (0.63, 0.55), (0.63, 0.63), (0.0, 0.65)],
        2.15,
        28,
        [0.0, 0.28, 0.0],
        Coat::Soil,
    ));

    // The board, its frame and the portrait.
    let half = PANEL / 2.0;
    parts.push(firm(worn(
        [PANEL + 0.46, PANEL + 0.46, 0.11],
        0.05,
        [0.0, PANEL_Y, FACE + 0.085],
        Coat::Mosaic(TURQUOISE),
    )));
    parts.push(slab(
        [PANEL + 0.06, PANEL + 0.06, 0.05],
        [0.0, PANEL_Y, FACE + 0.040],
        Coat::Shade,
    ));
    parts.push(pfp_panel(did, PANEL, [0.0, PANEL_Y, FACE]));
    let mut frame = Vec::new();
    for s in [-1.0_f32, 1.0] {
        for (from, to) in [
            (
                [s * (half + 0.045), -half - 0.09],
                [s * (half + 0.045), half + 0.09],
            ),
            (
                [-half - 0.09, s * (half + 0.046)],
                [half + 0.09, s * (half + 0.046)],
            ),
        ] {
            frame.push(strut(
                [from[0], PANEL_Y + from[1], FACE - 0.005],
                [to[0], PANEL_Y + to[1], FACE - 0.005],
                0.048,
                8,
                Coat::Honey.into(),
            ));
        }
        // What carries the board out of the tub.
        parts.push(firm(worn(
            [0.15, 1.45, 0.13],
            0.04,
            [s * 0.62, 1.50, FACE + 0.17],
            Coat::Honey,
        )));
        for t in [-1.0_f32, 1.0] {
            parts.push(drum(
                0.115,
                0.07,
                12,
                [
                    s * (half + 0.045),
                    PANEL_Y + t * (half + 0.045),
                    FACE - 0.012,
                ],
                Coat::Coral,
            ));
            let last = parts.len() - 1;
            parts[last] = tipped(parts[last].clone(), quat_x(FRAC_PI_2));
        }
    }
    parts.extend(bind(frame));

    // The leaf's two edges, an outer and an inner one to a side.
    for s in [-1.0_f32, 1.0] {
        let edge = [
            [0.16, 0.80, 0.02, 0.125],
            [0.62, 1.20, 0.02, 0.120],
            [1.22, 1.90, 0.02, 0.112],
            [1.52, 2.75, 0.02, 0.104],
            [1.46, 3.60, 0.02, 0.095],
            [1.08, 4.38, 0.02, 0.085],
            [0.52, 4.95, 0.02, 0.074],
            [0.14, 5.32, 0.02, 0.062],
            [0.05, 5.60, 0.0, 0.050],
        ];
        parts.push(limb(
            &edge.map(|[x, y, z, r]| [s * x, y, z + 0.035 * s, r]),
            [8, 3],
            Coat::Ash,
        ));
        // Veins from the edge to the board.
        for (y0, x0, y1) in [
            (1.86, 1.19, 2.20),
            (3.30, 1.50, 3.05),
            (4.20, 1.18, 3.80_f32),
        ] {
            parts.push(strut(
                [s * x0, y0, 0.03],
                [s * (half + 0.16), y1, FACE + 0.10],
                0.040,
                6,
                Coat::Ash.into(),
            ));
        }
    }
    // The tip curls over to the front, and the lamp hangs from it.
    parts.push(limb(
        &[
            [0.0, 5.45, 0.0, 0.070],
            [0.0, 5.78, -0.06, 0.058],
            [0.0, 5.98, -0.32, 0.048],
            [0.0, 5.90, -0.62, 0.040],
            [0.0, 5.66, -0.72, 0.034],
            [0.0, 5.52, -0.58, 0.036],
        ],
        [7, 3],
        Coat::Ash,
    ));
    let lamp = [0.0, 4.78, -0.66];
    parts.push(strut(
        [0.0, 5.0, -0.66],
        [0.0, 5.66, -0.71],
        0.012,
        4,
        Coat::Bog.into(),
    ));
    parts.push(lit(
        thrown(
            &[
                (0.0, 0.26),
                (0.05, 0.25),
                (0.20, 0.09),
                (0.18, -0.08),
                (0.24, -0.18),
                (0.0, -0.10),
            ],
            14,
            lamp,
            glow(LAMPLIGHT, 1.7),
        ),
        Lamp::Street { over: 4.3 },
    ));

    // The fan of glass behind it all.
    let glass = [
        Glass::Rose,
        Glass::Amber,
        Glass::Leaf,
        Glass::Sky,
        Glass::Leaf,
        Glass::Amber,
        Glass::Rose,
    ];
    for (i, glass) in glass.into_iter().enumerate() {
        let lean = 0.40 * (i as f32 - 3.0);
        let long = 1.0 + 0.10 * (3.0 - (i as f32 - 3.0).abs());
        let petal = blade(
            -FRAC_PI_2,
            &[
                [0.0, 0.55, 0.012],
                [0.02, 1.25, 0.040],
                [0.05, 1.95, 0.050],
                [0.02, 2.45, 0.036],
                [-0.10, 2.85, 0.003],
            ]
            .map(|[out, up, thick]| [out, up * long, thick]),
            8.5,
            [10, 4],
            Coat::Cells(glass).into(),
        );
        // Each a hand's breadth behind its neighbour on the inside.
        let back = 0.24 + 0.055 * (i as f32 - 3.0).abs();
        parts.extend(carried(vec![petal], [0.0, 2.55, back], quat_z(-lean), 1.0));
    }
    // Their stalk: two ribs and a boss of tiles where all of them meet.
    parts.push(firm(worn(
        [0.42, 2.0, 0.12],
        0.04,
        [0.0, 1.85, 0.16],
        Coat::Boards,
    )));
    for (r, z, coat) in [
        (0.70, 0.40, Coat::Mosaic(CORAL)),
        (0.46, 0.44, Coat::Mosaic(TURQUOISE)),
        (0.18, 0.49, Coat::Saffron),
    ] {
        parts.push(crate::catalogue::items::util::disc(
            r,
            0.20,
            24,
            [0.0, 2.88, z],
            coat,
        ));
    }

    parts.push(planting());
    assemble(parts)
}

fn planting() -> Generator {
    let y = RIM - 0.09;
    let mut bed = Garden::new(113);
    for (i, a) in turns(16) {
        let at = [1.20 * a.cos(), y, 0.50 * a.sin()];
        let turn = outward(a);
        bed = match i % 4 {
            0 => bed.with(Plant::Fern(0.62), at, turn),
            1 => bed.with(Plant::Nasturtium(6.0), at, turn),
            2 => bed.with(Plant::Lavender(0.95), at, turn),
            _ => bed.with(Plant::Ivy(2.0), at, turn),
        };
    }
    bed.all([
        (Plant::Tuft(1.4), [0.35, y, -0.25], 0.0),
        (Plant::Tuft(1.5), [-0.40, y, -0.28], 70.0),
        (Plant::Rose(1.5), [0.0, y + 0.02, -0.32], 0.0),
        (Plant::Rose(1.4), [0.75, y + 0.02, -0.26], 30.0),
        (Plant::Rose(1.4), [-0.78, y + 0.02, -0.24], -30.0),
        (Plant::Hollyhock(1.7), [1.22, y, 0.26], 140.0),
        (Plant::Hollyhock(1.5), [-1.24, y, 0.24], 220.0),
        (Plant::Sunflower(1.5), [0.55, y, 0.36], 180.0),
        (Plant::Sunflower(1.3), [-0.45, y, 0.38], 170.0),
        (Plant::Fern(1.0), [2.05, 0.0, -0.35], 60.0),
        (Plant::Lavender(1.4), [-2.02, 0.0, -0.20], 300.0),
        (Plant::Tuft(1.6), [-1.95, 0.0, 0.55], 0.0),
        (Plant::Tuft(1.5), [2.0, 0.0, 0.62], 0.0),
        (Plant::Butterfly(1.1), [1.45, 1.95, -0.62], 25.0),
    ])
    .grown()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&SolarpunkMonument, "did:plc:test");
    }
}
