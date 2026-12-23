//! Owner Billboard - the Roadside monument (#975). The room owner's picture
//! is the star of a road sign: a sunset box on two slanting legs, an arrow
//! set with bulbs that swoops over it and points right at the face, a star
//! on top. Its bulbs run toward the picture; behind it the same shape shows
//! the sun going down. The front is -Z.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use crate::catalogue::items::util::{
    attach, bind, boss, firm, footing, id_quat, limb, nest, pfp_panel, planted, quat_y, slab, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::signs::{self, Pen, front};
use super::{desert, fx};

/// The picture's side and its middle's height.
const PANEL: f32 = 1.75;
const PANEL_Y: f32 = 2.75;
/// The plane of the board's face.
const FACE: f32 = -0.16;

pub struct RoadsideMonument;

impl CatalogueEntry for RoadsideMonument {
    fn slug(&self) -> &'static str {
        "roadside_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Billboard"
    }
    fn description(&self) -> &'static str {
        "Sunset road sign round the room owner's picture, a swooping arrow of bulbs pointing right at it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Roadside]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.5,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

fn build_tree(did: &str) -> Generator {
    let base = firm(worn(
        [3.2, 0.40, 1.5],
        0.45,
        [0.0, 0.14, 0.0],
        Coat::Concrete,
    ));
    let mut parts = Vec::new();
    // Two legs that lean apart, and the solid the board hides.
    for (side, foot) in [(1.0_f32, 0.62), (-1.0, 0.78)] {
        parts.push(limb(
            &[
                [side * foot, 0.28, 0.02, 0.105],
                [side * (foot + 0.28), 2.0, 0.02, 0.085],
                [side * (foot + 0.55), 3.9, 0.02, 0.07],
            ],
            [10, 2],
            Coat::Mint,
        ));
    }
    parts.push(firm(slab(
        [2.3, 2.5, 0.20],
        [0.0, PANEL_Y, 0.02],
        Coat::Dark,
    )));
    let mut pen = Pen::new();
    // The box: a palette in cherry round a square of dusk.
    let shape = signs::smooth(
        &[
            [-1.55, -0.55],
            [-1.62, 0.55],
            [-1.25, 1.35],
            [0.0, 1.30],
            [1.35, 1.50],
            [1.66, 0.50],
            [1.40, -0.95],
            [0.55, -1.35],
            [-0.80, -1.28],
        ],
        4,
    );
    signs::board(
        &mut pen,
        &shape,
        0.34,
        [Coat::Cherry, Coat::Dusk, Coat::Chrome],
    );
    let mat = signs::plate(PANEL + 0.24, PANEL + 0.24, 0.10);
    pen.block(
        Coat::Dusk,
        [PANEL + 0.10, PANEL + 0.10, 0.03],
        [0.0, 0.0, 0.018],
    );
    let rim = (PANEL + 0.12) / 2.0;
    for (at, size) in [
        ([0.0, rim, 0.03], [PANEL + 0.26, 0.10, 0.08]),
        ([0.0, -rim, 0.03], [PANEL + 0.26, 0.10, 0.08]),
        ([rim, 0.0, 0.03], [0.10, PANEL + 0.02, 0.078]),
        ([-rim, 0.0, 0.03], [0.10, PANEL + 0.02, 0.078]),
    ] {
        pen.block(Coat::Cream, size, at);
    }
    signs::tube(
        &mut pen,
        Coat::Gold,
        &signs::closed(&signs::sized(&mat, 1.075, [0.0, 0.0])),
        0.018,
    );
    signs::tube(
        &mut pen,
        Coat::Pink,
        &signs::closed(&signs::sized(&shape, 0.955, [0.0, 0.0])),
        0.022,
    );
    // Its back: the sun going down in stripes, and the cactus.
    let mut rear = Pen::new();
    signs::saguaro().draw(&mut rear, 2.35, [0.0, 0.0], 0.026);
    signs::tube(
        &mut rear,
        Coat::Pink,
        &signs::closed(&signs::sized(
            &shape.iter().map(|[x, y]| [-x, *y]).collect::<Vec<_>>(),
            0.955,
            [0.0, 0.0],
        )),
        0.022,
    );
    pen.set(&rear, [0.0, 0.0, -0.34], front());
    let at = [0.0, PANEL_Y, FACE];
    // The arrow: from behind the board's shoulder up over it, round, and
    // down to the edge of the picture.
    let spine = signs::flowing(
        &[
            [1.05, 1.42],
            [0.30, 2.08],
            [-0.75, 2.10],
            [-1.70, 1.62],
            [-2.10, 0.75],
            [-1.94, -0.05],
            [-1.55, -0.38],
        ],
        4,
    );
    let cut = signs::ribbon(&spine, [0.26, 0.38], Some([0.40, 0.36]));
    let mut arrow = Pen::new();
    signs::board(
        &mut arrow,
        &cut,
        0.17,
        [Coat::Amber, Coat::Amber, Coat::Cream],
    );
    pen.set(&arrow, [0.0, 0.0, 0.06], id_quat());
    let mut parts_after = Vec::new();
    let bulbs = signs::spaced(&spine, 18);
    let mut glass = Pen::new();
    let near = [at[0], at[1], at[2] - 0.06];
    parts_after.extend(signs::chasing(&mut glass, &bulbs, 0.055, near, front()));
    parts_after.push(glass.part(near, front()));
    // A star over the high shoulder.
    let mut star = Pen::new();
    signs::sputnik(
        &mut star,
        [0.0; 3],
        0.52,
        15,
        [Coat::Chrome, Coat::Gold, Coat::Cherry],
    );
    pen.rod(
        Coat::Chrome,
        [1.02, 1.35, -0.17],
        [1.02, 2.1, -0.17],
        0.035,
        0.2,
    );
    let hub = [-1.02, PANEL_Y + 2.12, FACE + 0.17];
    parts_after.push(star.part(hub, front()));
    parts_after.push(boss([0.125; 3], [8, 12], hub, Coat::Bulb));
    let mut frame = pen.part(at, front());
    frame.audio = fx::neon_buzz();
    parts_after.push(frame);
    parts_after.push(pfp_panel(did, PANEL, [0.0, PANEL_Y, FACE - 0.040]));
    // Desert at its foot.
    parts.push(desert::drift(
        [1.15, 0.17, 0.42],
        [-0.35, 0.29, -0.32],
        0.08,
    ));
    parts.push(desert::drift([0.95, 0.14, 0.38], [0.55, 0.29, 0.42], -0.15));
    parts.push(planted(
        desert::agave(0.40),
        [-0.98, 0.42, -0.36],
        id_quat(),
    ));
    parts.push(planted(
        desert::agave(0.40),
        [0.95, 0.38, -0.30],
        quat_y(0.7),
    ));
    parts.push(planted(
        desert::agave(0.40),
        [0.75, 0.40, 0.42],
        quat_y(1.4),
    ));
    let mut sign = nest(base, bind(parts));
    for part in parts_after {
        attach(&mut sign, part);
    }
    attach(&mut sign, footing(2.9, 1.3, [0.0, 0.0], 2.5));
    sign
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&RoadsideMonument, "did:plc:test");
    }
}
