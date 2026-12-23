//! Owner Notice Board - the Wild West identity monument (#975): the poster
//! everyone in town has seen. A little false front all by itself, on a
//! boardwalk: turquoise boards between two turned posts, a sunburst with
//! gilt finials over them, and the owner's likeness in a gilt frame where a
//! travelling show would hang its star. Under it the small papers of the
//! week are pinned up - a boot, a cup, a horseshoe, a hat - and a lantern
//! hangs from an iron arm. Behind, it is props and raw boards.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use crate::catalogue::items::util::{
    attach, bind, boss, carried, firm, footing, id_quat, pfp_panel, plus, quat_y, quat_z, slab,
    tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, TURQUOISE};
use super::desert::{barrel_cactus, tuft};
use super::joinery::{arm, balustrade, boardwalk, fretwork, lantern, rod, turned_post};
use super::signs::{Picture, cutout, star, sunburst};

const PANEL: f32 = 1.8;
const PANEL_Y: f32 = 3.0;

pub struct WildWestMonument;

impl CatalogueEntry for WildWestMonument {
    fn slug(&self) -> &'static str {
        "wild_west_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Notice Board"
    }
    fn description(&self) -> &'static str {
        "Notice board like a show's poster: the owner's likeness in a gilt frame under a sunburst, papers pinned below."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::WildWest]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.6,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

/// The boardwalk's top, the posts' middle on X, the boards' upper edge.
const SOLE: f32 = 0.34;
const POST: f32 = 1.42;
const TOP: f32 = 4.30;
/// The boards' face, to the front.
const FACE: f32 = -0.08;

/// A paper pinned to the boards, its middle at `at`: a picture and lines
/// nobody has to read.
fn paper(
    at: [f32; 2],
    [wide, tall]: [f32; 2],
    lean: f32,
    shows: Picture,
    ink: Coat,
) -> Vec<Generator> {
    let mut parts = vec![
        slab([wide, tall, 0.022], [0.0, 0.0, 0.0], Coat::Cream),
        rod(
            [0.0, tall * 0.44, -0.01],
            [0.0, tall * 0.44, -0.03],
            [0.018; 2],
            Coat::Red,
        ),
    ];
    let u = wide * 0.62;
    parts.extend(shows.of([u, u * 0.92], [0.0, -tall * 0.16, -0.028], ink));
    for (i, share) in [0.76, 0.52].into_iter().enumerate() {
        let y = -tall * (0.27 + 0.11 * i as f32);
        parts.push(slab(
            [wide * share, 0.022, 0.012],
            [0.0, y, -0.012],
            Coat::Dark,
        ));
    }
    carried(bind(parts), [at[0], at[1], FACE - 0.030], quat_z(lean), 1.0)
}

fn build_tree(did: &str) -> Generator {
    let mut root = firm(slab([3.4, 0.20, 1.6], [0.0, 0.10, 0.0], Coat::PaleRock));
    attach(&mut root, footing(3.3, 1.5, [0.0, 0.0], 2.6));
    let mut small = boardwalk([3.24, 0.16, 1.44], [0.0, SOLE, 0.0], Coat::Boards(0.20));
    // The boards, dark behind the likeness, and the likeness.
    small.push(firm(slab(
        [2.0 * POST - 0.10, TOP - 0.62, 0.12],
        [0.0, (TOP + 0.62) / 2.0, -0.02],
        Coat::Siding(TURQUOISE),
    )));
    // Honest raw boards behind.
    small.push(firm(slab(
        [2.0 * POST - 0.12, TOP - 0.64, 0.05],
        [0.0, (TOP + 0.62) / 2.0, 0.06],
        Coat::OldBoards(0.22),
    )));
    small.push(firm(slab(
        [PANEL + 0.12, PANEL + 0.12, 0.06],
        [0.0, PANEL_Y, FACE - 0.02],
        Coat::Dark,
    )));
    attach(
        &mut root,
        pfp_panel(did, PANEL, [0.0, PANEL_Y, FACE - 0.065]),
    );
    // A gilt frame, a second one in red round it, bosses on its corners.
    let half = PANEL / 2.0;
    for (out, wide, z, coat) in [
        (half + 0.05, 0.10, -0.115, Coat::Gilt),
        (half + 0.135, 0.09, -0.09, Coat::Oxblood),
    ] {
        for e in [-1.0, 1.0] {
            small.push(slab(
                [wide, 2.0 * out + wide, 0.10],
                [e * out, PANEL_Y, FACE + z + 0.05],
                coat,
            ));
            small.push(slab(
                [2.0 * out - wide, wide, 0.10],
                [0.0, PANEL_Y + e * out, FACE + z + 0.05],
                coat,
            ));
        }
    }
    for x in [-1.0, 1.0] {
        for y in [-1.0, 1.0] {
            let at = [x * (half + 0.09), PANEL_Y + y * (half + 0.09), FACE - 0.05];
            small.push(rod(
                at,
                plus(at, [0.0, 0.0, -0.08]),
                [0.11, 0.09],
                Coat::Oxblood,
            ));
            small.push(rod(
                plus(at, [0.0, 0.0, -0.07]),
                plus(at, [0.0, 0.0, -0.11]),
                [0.060, 0.030],
                Coat::Gilt,
            ));
        }
    }
    // Two posts with their brackets, gilt at their tips.
    let post = bind(turned_post(
        TOP + 0.28 - SOLE,
        0.24,
        [Coat::Cream, Coat::Oxblood],
    ));
    for e in [-1.0, 1.0] {
        small.extend(carried(post.clone(), [e * POST, SOLE, 0.0], id_quat(), 1.0));
        small.push(firm(slab(
            [0.20, 1.7, 0.20],
            [e * POST, SOLE + 0.87, 0.0],
            Coat::Cream,
        )));
        small.push(rod(
            [e * POST, TOP + 0.27, 0.0],
            [e * POST, TOP + 0.52, 0.0],
            [0.13, 0.05],
            Coat::Oxblood,
        ));
        small.push(boss(
            [0.095; 3],
            [8, 12],
            [e * POST, TOP + 0.58, 0.0],
            Coat::Gilt,
        ));
        // Props behind, down to the boardwalk's edge.
        small.push(rod(
            [e * 0.95, 3.2, 0.06],
            [e * 1.05, SOLE, 0.64],
            [0.050; 2],
            Coat::Silver,
        ));
        small.push(fretwork(
            [e * (POST + 0.10), TOP - 0.02, 0.0],
            [0.20, 0.42],
            e,
            Coat::Cream,
        ));
    }
    // The crown: a moulding, a row of teeth under it, the half sun.
    small.push(slab(
        [2.0 * POST + 0.42, 0.13, 0.50],
        [0.0, TOP + 0.02, -0.04],
        Coat::Cream,
    ));
    small.push(slab(
        [2.0 * POST + 0.30, 0.08, 0.40],
        [0.0, TOP + 0.12, -0.04],
        Coat::Oxblood,
    ));
    for i in 0..11 {
        let x = -1.20 + 0.24 * i as f32;
        small.push(slab(
            [0.08, 0.14, 0.15],
            [x, TOP - 0.10, FACE - 0.05],
            Coat::Oxblood,
        ));
    }
    small.extend(sunburst(
        1.06,
        13,
        [0.0, TOP + 0.15, -0.06],
        [Coat::Mustard, Coat::Oxblood],
    ));
    let mut rear = sunburst(1.02, 13, [0.0, TOP + 0.15, 0.06], [Coat::Silver, Coat::Raw]);
    rear.pop();
    small.extend(rear);
    small.push(rod(
        [0.0, TOP + 0.10, 0.03],
        [0.0, TOP + 1.42, 0.03],
        [0.045, 0.030],
        Coat::Raw,
    ));
    small.push(boss(
        [0.085; 3],
        [8, 12],
        [0.0, TOP + 1.46, 0.03],
        Coat::Gilt,
    ));
    // The week's papers.
    for (x, y, size, lean, shows, ink) in [
        (
            -1.02,
            1.42,
            [0.42, 0.58],
            0.05,
            Picture::Boot,
            Coat::Oxblood,
        ),
        (-0.36, 1.36, [0.56, 0.46], -0.04, Picture::Bull, Coat::Dark),
        (0.34, 1.42, [0.40, 0.56], 0.03, Picture::Cup, Coat::Oxblood),
        (0.98, 1.38, [0.50, 0.48], -0.06, Picture::Hat, Coat::Dark),
    ] {
        small.extend(paper([x, y], size, lean, shows, ink));
    }
    // A ledge under the papers, and a low rail either side.
    small.push(slab(
        [2.60, 0.06, 0.26],
        [0.0, 0.98, FACE - 0.10],
        Coat::Cream,
    ));
    small.extend(balustrade(
        [0.0, SOLE, FACE - 0.10],
        0,
        [-1.24, 1.24],
        0.60,
        [Coat::Cream, Coat::Oxblood],
    ));
    // The lantern, clear of the likeness.
    let tip = [POST + 0.02, 3.55, -0.74];
    small.extend(arm([POST, 3.55, -0.10], tip));
    small.extend(lantern(tip, 0.10, Some(2.6)));
    // A hat somebody left on the other post, and battens across the back.
    let hat = [-POST, 2.42, -0.16];
    small.push(rod(
        plus(hat, [0.0, 0.02, 0.06]),
        plus(hat, [0.0, 0.0, -0.10]),
        [0.016; 2],
        Coat::Iron,
    ));
    small.push(tipped(
        slab(
            [0.36, 0.40, 0.025],
            plus(hat, [0.0, -0.10, -0.03]),
            Coat::Saddle,
        ),
        quat_z(0.1),
    ));
    small.push(rod(
        plus(hat, [0.0, -0.08, -0.03]),
        plus(hat, [0.0, -0.10, -0.15]),
        [0.13, 0.095],
        Coat::Saddle,
    ));
    for y in [1.1, 2.5, 3.9] {
        small.push(slab([2.60, 0.16, 0.05], [0.0, y, 0.10], Coat::Raw));
    }
    small.push(cutout(&star(0.11), [0.0, TOP + 0.02, -0.31], Coat::Gilt));
    small.extend(carried(
        barrel_cactus(0.17),
        [1.36, SOLE, -0.52],
        id_quat(),
        1.0,
    ));
    small.extend(carried(
        tuft(0.24, 6),
        [-1.52, 0.20, -0.72],
        quat_y(1.0),
        1.0,
    ));
    for part in bind(small) {
        attach(&mut root, part);
    }
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&WildWestMonument, "did:plc:test");
    }
}
