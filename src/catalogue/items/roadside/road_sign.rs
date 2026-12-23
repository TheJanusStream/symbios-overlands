//! Road Sign - a Roadside prop. A slim mint post that says what the next
//! exit has in pictures: a sunset disc with the cup, a boomerang with the
//! moon, and a cherry arrow set with bulbs that points the way. Both of its
//! sides read, for it lines the road; its front looks to -Z.

use crate::catalogue::items::util::{bind, boss, cut_round, drum, firm, id_quat, nest};
use crate::catalogue::{CatalogueEntry, Footprint, Lining, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::coats::Coat;
use super::desert;
use super::signs::{self, Pen, back, front};

pub struct RoadSign;

impl CatalogueEntry for RoadSign {
    fn slug(&self) -> &'static str {
        "road_sign"
    }
    fn name(&self) -> &'static str {
        "Road Sign"
    }
    fn description(&self) -> &'static str {
        "Slim mint post with pictures for signs: a coffee cup, the moon, and a cherry arrow set with bulbs."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn lines_paths(&self) -> Option<Lining> {
        Some(Lining::Post {
            stride: 60.0,
            face: 0.0,
        })
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Roadside]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        super::ROADSIDE_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.2,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn build_tree() -> Generator {
    let post = firm(drum(0.058, 3.90, 10, [0.0, 1.95, 0.0], Coat::Mint));
    let mut parts = vec![
        cut_round(
            &[
                (0.0, 0.0),
                (0.21, 0.0),
                (0.20, 0.07),
                (0.10, 0.11),
                (0.075, 0.26),
                (0.0, 0.26),
            ],
            14,
            [0.0; 3],
            Coat::Cream,
        ),
        desert::drift([0.50, 0.09, 0.32], [0.12, 0.0, 0.06], 0.4),
    ];
    // Both sides are one drawing each, mirrored by the turn: the arrow points
    // the same way along the road from either.
    parts.push(boards(1.0).part([0.0; 3], front()));
    parts.push(boards(-1.0).part([0.0; 3], back()));
    let mut star = Pen::new();
    let coats = [Coat::Chrome, Coat::Amber, Coat::Cherry];
    let hub = [0.0, 3.96, 0.0];
    signs::sputnik(&mut star, hub, 0.24, 11, coats);
    // The heart of the star burns.
    parts.push(boss([0.060; 3], [6, 10], hub, Coat::Bulb));
    parts.push(star.here());
    nest(post, bind(parts))
}

/// How thick the boards are; the post runs up inside them.
const DEEP: f32 = 0.15;

/// The boards as one of the two sides shows them: `way` is where the arrow
/// points, to the right or to the left.
fn boards(way: f32) -> Pen {
    let mut pen = Pen::new();
    let mut half = |outline: &[[f32; 2]], [face, edge]: [Coat; 2], wide: f32, proud: f32| {
        // Each side draws its own half of the box, and where two boards lap
        // one rim stands prouder than the other; a seam is left between.
        let outline = &signs::rim(outline)[..];
        let mut own = Pen::new();
        own.sheet(face, outline, 0.0);
        own.ring(
            edge,
            outline,
            wide,
            DEEP / 2.0 + 0.012,
            proud - 0.006 - DEEP / 4.0,
        );
        pen.set(&own, [0.0, 0.0, DEEP / 2.0], id_quat());
    };
    // The arrow comes round from behind the post and dips where it points.
    let spine = signs::flowing(
        &[
            [way * -0.62, 1.93],
            [way * -0.30, 2.10],
            [way * 0.12, 2.06],
            [way * 0.48, 1.84],
        ],
        3,
    );
    let arrow = signs::ribbon(&spine, [0.20, 0.30], Some([0.40, 0.30]));
    half(&arrow, [Coat::Cherry, Coat::Cream], 0.035, 0.012);
    let disc = signs::circle([way * -0.16, 3.30], 0.42, 24);
    half(&disc, [Coat::Dusk, Coat::Sunset], 0.045, 0.024);
    let shield: Vec<[f32; 2]> = signs::boomerang(1.05, 0.72)
        .into_iter()
        .map(|[x, y]| [way * (x + 0.10), y + 2.56])
        .collect();
    half(&shield, [Coat::Mint, Coat::Chrome], 0.035, 0.018);
    let mut face = Pen::new();
    signs::bulbs(
        &mut face,
        Coat::Bulb,
        &signs::spaced(&spine, 7),
        0.034,
        0.035,
    );
    signs::cup().draw(&mut face, 0.62, [way * -0.16 + 0.01, 3.30], 0.012);
    signs::steam(1.0).light(&mut face, 0.56, [way * -0.16 + 0.01, 3.30], 0.010);
    signs::moon().draw(&mut face, 0.40, [way * 0.10, 2.60], 0.011);
    pen.set(&face, [0.0, 0.0, DEEP / 2.0], id_quat());
    pen
}
