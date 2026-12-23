//! Notice board - a Civic/Campus prop (#972). A blue board in an oak frame
//! under a little copper roof with an owl on its ridge, papered with what a
//! university puts up: the concert, the owls' ball, a found glove, a room to
//! let. Under it a shelf where anybody takes a book and leaves one.

use crate::catalogue::items::util::{
    boss, carried, disc, firm, id_quat, jitter, limb, nest, quat_x, quat_y, quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::emblems::{fallen, owl};

pub struct NoticeBoard;

impl CatalogueEntry for NoticeBoard {
    fn slug(&self) -> &'static str {
        "notice_board"
    }
    fn name(&self) -> &'static str {
        "Notice Board"
    }
    fn description(&self) -> &'static str {
        "A blue notice board full of posters under a copper roof with an owl, and a shelf of books to share."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CivicCampus]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CAMPUS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The board's half width, and its middle's height.
const HALF: f32 = 0.80;
const MIDDLE: f32 = 1.47;

/// A sheet of `size` pinned at `(x, y)` on the board's front, a little
/// askew, `on` steps over the ones under it; `drawn` is what is on it, about
/// its middle, x and y in the sheet's own half sizes.
fn sheet(
    at: [f32; 2],
    size: [f32; 2],
    coat: Coat,
    tilt: f32,
    on: usize,
    drawn: &[([f32; 2], [f32; 2], Coat)],
) -> Vec<Generator> {
    let mut parts = vec![slab([size[0], size[1], 0.010], [0.0; 3], coat)];
    for (i, &([x, y], [w, h], ink)) in drawn.iter().enumerate() {
        let at = [
            x * size[0] / 2.0,
            y * size[1] / 2.0,
            -0.006 - 0.0013 * i as f32,
        ];
        parts.push(if w > 0.0 {
            slab([w * size[0], h * size[1], 0.010], at, ink)
        } else {
            disc(h * size[0], 0.010, 16, at, ink)
        });
    }
    parts.push(boss(
        [0.014, 0.014, 0.010],
        [6, 8],
        [0.0, 0.44 * size[1], -0.010],
        Coat::Gilt,
    ));
    let z = -0.040 - 0.012 * on as f32;
    carried(parts, [at[0], MIDDLE + at[1], z], quat_z(tilt), 1.0)
}

/// The papers of one side.
fn papers() -> Vec<Generator> {
    let lines = [
        ([0.0, 0.45], [0.70, 0.09], Coat::Blue),
        ([-0.1, 0.10], [0.62, 0.05], Coat::Iron),
        ([0.0, -0.15], [0.70, 0.05], Coat::Iron),
        ([-0.2, -0.40], [0.50, 0.05], Coat::Iron),
    ];
    let mut parts = sheet(
        [0.42, 0.06],
        [0.52, 0.74],
        Coat::Canvas,
        0.03,
        0,
        // The concert: a red sun over a blue sea.
        &[
            ([0.0, 0.18], [0.0, 0.30], Coat::Scarlet),
            ([0.0, -0.45], [0.94, 0.40], Coat::Blue),
            ([0.0, -0.32], [0.70, 0.02], Coat::Paper),
            ([0.05, -0.50], [0.50, 0.02], Coat::Paper),
            ([0.0, -0.72], [0.62, 0.05], Coat::Gilt),
        ],
    );
    parts.extend(sheet(
        [-0.13, 0.17],
        [0.42, 0.52],
        Coat::Wine,
        -0.05,
        1,
        // The ball: an owl's face in a gold round.
        &[
            ([0.0, 0.12], [0.0, 0.34], Coat::Gold),
            ([-0.30, 0.20], [0.0, 0.13], Coat::Paper),
            ([0.30, 0.20], [0.0, 0.13], Coat::Paper),
            ([-0.30, 0.20], [0.0, 0.055], Coat::Iron),
            ([0.30, 0.20], [0.0, 0.055], Coat::Iron),
            ([0.0, -0.75], [0.7, 0.07], Coat::Paper),
        ],
    ));
    parts.extend(sheet(
        [-0.55, 0.22],
        [0.27, 0.36],
        Coat::Paper,
        0.06,
        0,
        &lines,
    ));
    parts.extend(sheet(
        [-0.50, -0.22],
        [0.36, 0.26],
        Coat::Gold,
        -0.04,
        0,
        &lines[..3],
    ));
    parts.extend(sheet(
        [-0.10, -0.28],
        [0.22, 0.30],
        Coat::Paper,
        0.08,
        0,
        &lines,
    ));
    parts
}

fn build_tree() -> Generator {
    let post = |x: f32| firm(slab([0.11, 2.12, 0.11], [x, 1.06, 0.0], Coat::Oak));
    let mut parts = vec![
        post(HALF + 0.06),
        firm(slab(
            [2.0 * HALF + 0.03, 1.12, 0.06],
            [0.0, MIDDLE, 0.0],
            Coat::Blue,
        )),
    ];
    for y in [MIDDLE - 0.58, MIDDLE + 0.58] {
        parts.push(slab(
            [2.0 * HALF + 0.04, 0.08, 0.10],
            [0.0, y, 0.0],
            Coat::Oak,
        ));
    }
    parts.extend(papers());
    // The other side is read too, by those who wait: two sheets, turned round.
    parts.extend(carried(
        [
            sheet(
                [0.35, 0.1],
                [0.42, 0.56],
                Coat::Canvas,
                0.04,
                0,
                &[
                    ([0.0, 0.2], [0.0, 0.28], Coat::Blue),
                    ([0.0, 0.2], [0.0, 0.17], Coat::Gold),
                    ([0.0, -0.6], [0.7, 0.08], Coat::Wine),
                ],
            ),
            sheet(
                [-0.3, 0.0],
                [0.30, 0.40],
                Coat::Paper,
                -0.05,
                0,
                &[
                    ([0.0, 0.5], [0.7, 0.1], Coat::Wine),
                    ([0.0, 0.0], [0.7, 0.05], Coat::Iron),
                    ([0.0, -0.3], [0.6, 0.05], Coat::Iron),
                ],
            ),
        ]
        .concat(),
        [0.0; 3],
        quat_y(std::f32::consts::PI),
        1.0,
    ));
    // The roof: two copper slopes on their gables, a round ridge.
    for e in [-1.0_f32, 1.0] {
        parts.push(tipped(
            firm(slab(
                [2.12, 0.035, 0.46],
                [0.0, 2.235, e * 0.185],
                Coat::Seamed,
            )),
            quat_x(e * 0.62),
        ));
        parts.push(tipped(
            slab([2.10, 0.09, 0.03], [0.0, 2.09, e * 0.355], Coat::White),
            quat_x(e * 0.62),
        ));
        // A brace from each post to the eaves.
        for x in [-HALF - 0.06, HALF + 0.06] {
            parts.push(limb(
                &[
                    [x, 1.84, e * 0.04, 0.022],
                    [x, 1.98, e * 0.17, 0.024],
                    [x, 2.09, e * 0.30, 0.022],
                ],
                [6, 3],
                Coat::Oak,
            ));
        }
    }
    parts.push(limb(
        &[[-1.09, 2.36, 0.0, 0.030], [1.09, 2.36, 0.0, 0.030]],
        [8, 2],
        Coat::Patina,
    ));
    parts.extend(carried(
        owl(Coat::Patina, Coat::Gilt),
        [0.0, 2.36, 0.0],
        id_quat(),
        0.36,
    ));
    // The shelf and its books.
    parts.push(firm(slab(
        [2.0 * HALF + 0.03, 0.035, 0.24],
        [0.0, 0.50, 0.0],
        Coat::Oak,
    )));
    parts.push(slab(
        [2.0 * HALF + 0.03, 0.30, 0.025],
        [0.0, 0.66, 0.10],
        Coat::Oak,
    ));
    let mut x = -0.69;
    for i in 0..13 {
        let wide = 0.055 + 0.018 * jitter(i, 5);
        let high = 0.24 + 0.035 * jitter(i, 6);
        x += wide / 2.0;
        let coat = [
            Coat::Wine,
            Coat::Blue,
            Coat::Canvas,
            Coat::Moss,
            Coat::Leather,
            Coat::Gold,
        ][(i * 5 + i / 6) % 6];
        // One leans where a book is missing.
        let lean = if i == 8 { 0.28 } else { 0.0 };
        parts.push(tipped(
            slab(
                [wide, high, 0.17],
                [
                    x + 0.03 * (lean > 0.0) as i32 as f32,
                    0.515 + high / 2.0,
                    0.0,
                ],
                coat,
            ),
            quat_z(lean),
        ));
        x += wide / 2.0 + if i == 8 { 0.13 } else { 0.004 };
    }
    parts.extend(fallen(
        &[
            [0.5, 0.0, -0.4],
            [-0.35, 0.0, -0.5],
            [-0.8, 0.0, 0.35],
            [0.4, 2.36, -0.13],
        ],
        0,
    ));
    nest(post(-HALF - 0.06), parts)
}
