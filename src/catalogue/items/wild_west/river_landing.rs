//! River landing - a Wild West leader for the shore. The packet has come up
//! for repair: a stern-wheeler stands on slipway timbers on the water side
//! (-Z), as white and as sawn as a wedding cake. Two decks on turned posts
//! with fretwork, a balustrade round the upper one, a long cabin with
//! arched lights, a glazed pilot house under a turquoise dome, two stacks
//! with gilt crowns and a star between them, and a red wheel aft.
//!
//! Behind her lies the wharf on its piles, a red freight shed with a door to
//! the river and one to the town, a turquoise ticket booth, cotton, casks and trunks, a jib crane with a bale on its hook
//! that sways, and two lamps at the head of the landing.
//!
//! The steamer is built as she stands: hull on the ways, main deck on its
//! guards, boiler deck, cabin and pilot house on that - each deck nested on
//! the one below, so a fought-over landing loses the boat whole rather than
//! leaving her stacks in the air.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use crate::catalogue::items::util::{
    attach, bind, boss, carried, cuboid_tapered_xz, cushion, drum, firm, footing, hoop, id_quat,
    nest, plus, prim, quat_mul, quat_x, quat_y, quat_z, slab, tipped, turning, turns, vane, wedge,
    windblown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{CREAM, Coat, OXBLOOD, TURQUOISE};
use super::desert::crow;
use super::fx;
use super::joinery::{
    Roof, arm, casing, cask, crate_box, door, fretwork, lantern, rod, sack, turned_post,
};
use super::signs::{arc, cutout, star, sunburst};

/// Spacing circle: the footing's half diagonal.
const CLEARANCE: f32 = 17.6;
/// The steamer: hull length, beam, depth, centre (x, z), and the top of
/// the ways her keel rests on.
const HULL_L: f32 = 20.0;
const BEAM: f32 = 5.6;
const HULL_D: f32 = 1.3;
const BOAT_X: f32 = -1.5;
const BOAT_Z: f32 = -7.0;
const WAYS_TOP: f32 = 0.45;
/// The wharf deck's top, its z span, and half its length.
const WHARF_TOP: f32 = 1.3;
const WHARF_Z: [f32; 2] = [-3.2, 10.2];
const WHARF_HALF_X: f32 = 13.5;
/// Her decks: the main deck's top, the boiler deck's, the cabin roof's.
const MAIN: f32 = WAYS_TOP + HULL_D + 0.16;
const BOILER: f32 = MAIN + 2.56;
const TEXAS: f32 = BOILER + 2.24;
/// Half her width at the guards.
const GUARD: f32 = (BEAM + 1.0) / 2.0;

pub struct RiverLanding;

impl CatalogueEntry for RiverLanding {
    fn slug(&self) -> &'static str {
        "river_landing"
    }
    fn name(&self) -> &'static str {
        "River Landing"
    }
    fn description(&self) -> &'static str {
        "Riverboat landing: a white stern-wheeler with gilt crowned stacks on the ways, a red freight shed, a jib crane."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1796).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::WildWest]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FRONTIER_BAND
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Shore
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A cotton bale: pressed sacking with three ties, standing on the origin,
/// the cotton showing at its ends.
fn bale() -> Vec<Generator> {
    let mut parts = vec![firm(cushion(
        [0.75, 0.375, 0.45],
        [0.35; 2],
        [10, 16],
        [0.0, 0.375, 0.0],
        Coat::Bone,
    ))];
    for x in [-0.42, 0.0, 0.42] {
        parts.push(slab([0.045, 0.765, 0.915], [x, 0.375, 0.0], Coat::Rope));
    }
    parts
}

/// The wheel: two iron-shod rims, spokes and buckets in red, on a shaft
/// that lies along Z.
fn stern_wheel(at: [f32; 3]) -> Vec<Generator> {
    const R: f32 = 2.2;
    const HALF: f32 = 2.1;
    let red = Coat::Oxblood;
    let on = |out: f32, turn: f32, z: f32| plus(at, [out * turn.cos(), out * turn.sin(), z]);
    let mut parts = Vec::new();
    for z in [-HALF, 0.0, HALF] {
        for r in [R - 0.05, R * 0.55] {
            parts.push(tipped(
                hoop([r, 0.055], [6, 36], plus(at, [0.0, 0.0, z]), red),
                quat_x(FRAC_PI_2),
            ));
        }
    }
    let mut small = vec![rod(
        plus(at, [0.0, 0.0, -HALF - 0.35]),
        plus(at, [0.0, 0.0, HALF + 0.35]),
        [0.16; 2],
        Coat::Iron,
    )];
    for (i, turn) in turns(12) {
        for z in [-HALF, 0.0, HALF] {
            let coat = if i % 2 == 0 { red } else { Coat::Cream };
            small.push(rod(
                on(0.1, turn, z),
                on(R - 0.02, turn, z),
                [0.062, 0.050],
                coat,
            ));
        }
        let bucket = slab(
            [0.09, 0.58, 2.0 * HALF + 0.20],
            on(R - 0.24, turn, 0.0),
            red,
        );
        small.push(tipped(bucket, quat_z(turn - FRAC_PI_2)));
    }
    for z in [-HALF - 0.12, HALF + 0.12] {
        small.push(rod(
            plus(at, [0.0, 0.0, z - 0.06]),
            plus(at, [0.0, 0.0, z + 0.06]),
            [0.34; 2],
            Coat::Gilt,
        ));
    }
    parts.extend(small);
    parts
}

/// One side of a deck, drawn to the front with its middle at the origin:
/// what a bay of the porch carries, set down `count` times over `long`.
fn along(bay: Vec<Generator>, long: f32, count: usize) -> Vec<Generator> {
    let step = long / count as f32;
    let bay = bind(bay);
    (0..count)
        .flat_map(|i| {
            let x = step * (i as f32 + 0.5) - long / 2.0;
            carried(bay.clone(), [x, 0.0, 0.0], id_quat(), 1.0)
        })
        .collect()
}

/// `side`, drawn to the front, on both sides of the boat: `out` from her
/// middle line, its middle at `x`, its foot at `y`.
fn both_sides(side: Vec<Generator>, x: f32, y: f32, out: f32) -> Vec<Generator> {
    let mut parts = carried(side.clone(), [x, y, BOAT_Z - out], id_quat(), 1.0);
    parts.extend(carried(side, [x, y, BOAT_Z + out], quat_y(PI), 1.0));
    parts
}

/// A stack with its bands, its breeching and its crown of gilt leaves.
fn stack(foot: [f32; 3], tall: f32) -> Vec<Generator> {
    let on = |y: f32| plus(foot, [0.0, y, 0.0]);
    let mut small = vec![
        drum(0.50, 0.22, 16, on(0.10), Coat::Oxblood),
        rod(on(tall - 0.10), on(tall + 0.36), [0.36, 0.60], Coat::Iron),
        drum(0.625, 0.07, 20, on(tall + 0.38), Coat::Gilt),
        drum(0.43, 0.10, 16, on(tall - 0.14), Coat::Gilt),
    ];
    for y in [1.6, 3.4, 5.2] {
        small.push(drum(0.395, 0.07, 16, on(y), Coat::Oxblood));
    }
    let leaf = [
        [-0.13, 0.0],
        [0.13, 0.0],
        [0.17, 0.20],
        [0.06, 0.26],
        [0.0, 0.42],
        [-0.06, 0.26],
        [-0.17, 0.20],
    ];
    let leaf = vec![tipped(
        cutout(&leaf, [0.0, tall + 0.38, -0.60], Coat::Gilt),
        quat_x(-0.30),
    )];
    for (_, turn) in turns(10) {
        small.extend(carried(leaf.clone(), foot, quat_y(turn), 1.0));
    }
    let mut parts = vec![firm(drum(0.37, tall, 16, on(tall / 2.0), Coat::Iron))];
    parts.extend(small);
    parts
}

/// The pilot house, glazed all round under a dome, on the cabin's roof.
fn pilot_house(at: [f32; 3]) -> Vec<Generator> {
    let on = |x: f32, y: f32, z: f32| plus(at, [x, y, z]);
    let mut parts = vec![firm(slab(
        [2.36, 0.72, 2.36],
        on(0.0, 0.36, 0.0),
        Coat::Cream,
    ))];
    let mut small = vec![
        slab([2.20, 1.00, 2.20], on(0.0, 1.20, 0.0), Coat::Candlelit),
        slab([2.62, 0.12, 2.62], on(0.0, 1.76, 0.0), Coat::Cream),
        slab([2.46, 0.09, 2.46], on(0.0, 0.74, 0.0), Coat::Oxblood),
        drum(1.12, 0.16, 24, on(0.0, 1.89, 0.0), Coat::Oxblood),
        rod(
            on(0.0, 2.82, 0.0),
            on(0.0, 3.40, 0.0),
            [0.050, 0.012],
            Coat::Gilt,
        ),
    ];
    let mut side = Vec::new();
    for x in [-1.12, -0.37, 0.37, 1.12] {
        side.push(slab([0.11, 1.02, 0.11], [x, 1.20, -1.13], Coat::Cream));
    }
    for x in [-0.745, 0.0, 0.745] {
        side.push(slab([0.64, 0.05, 0.06], [x, 1.34, -1.12], Coat::Cream));
        side.push(cutout(
            &arc([0.0, 0.30], [0.0, PI], 10),
            [x, 1.36, -1.155],
            Coat::Stained,
        ));
        side.push(slab([0.50, 0.40, 0.03], [x, 0.36, -1.19], Coat::Turquoise));
    }
    // A sawn edge under the roof.
    for i in 0..6 {
        let x = -1.10 + 0.44 * i as f32;
        side.push(cutout(
            &[
                [-0.20, 0.0],
                [0.20, 0.0],
                [0.15, -0.13],
                [0.0, -0.21],
                [-0.15, -0.13],
            ],
            [x, 1.71, -1.315],
            Coat::Cream,
        ));
    }
    let side = bind(side);
    for quarter in 0..4 {
        small.extend(carried(
            side.clone(),
            at,
            quat_y(FRAC_PI_2 * quarter as f32),
            1.0,
        ));
    }
    parts.push(boss(
        [1.10, 0.92, 1.10],
        [12, 24],
        on(0.0, 1.95, 0.0),
        Coat::Turquoise,
    ));
    parts.push(boss([0.12; 3], [8, 12], on(0.0, 2.90, 0.0), Coat::Gilt));
    parts.extend(small);
    parts
}

/// What stands on the boiler deck: the cabin with its row of arched lights,
/// its roof, the pilot house on that, and the stacks through it.
fn upper_works() -> Vec<Generator> {
    let [long, tall, wide] = [10.0, 2.2, 3.4];
    let x = BOAT_X + 1.0;
    let middle = [x, BOILER, BOAT_Z];
    let mut parts = vec![firm(slab(
        [long, tall, wide],
        plus(middle, [0.0, tall / 2.0, 0.0]),
        Coat::Siding(CREAM),
    ))];
    // One light of the cabin, and a pilaster between two.
    let light = vec![
        slab([0.94, 1.40, 0.04], [0.0, 1.02, -0.015], Coat::Oxblood),
        slab([0.74, 0.96, 0.05], [0.0, 0.92, -0.025], Coat::Candlelit),
        cutout(
            &arc([0.0, 0.37], [0.0, PI], 10),
            [0.0, 1.40, -0.052],
            Coat::Stained,
        ),
        slab([0.045, 0.95, 0.05], [0.0, 0.92, -0.035], Coat::Cream),
        slab([0.73, 0.045, 0.044], [0.0, 0.94, -0.035], Coat::Cream),
        slab([1.02, 0.09, 0.14], [0.0, 0.34, -0.04], Coat::Cream),
        slab([0.11, 2.02, 0.10], [0.80, 1.03, -0.01], Coat::Cream),
        slab([0.20, 0.10, 0.16], [0.80, 1.96, -0.03], Coat::Gilt),
    ];
    let mut small = both_sides(along(light, 9.6, 6), x, BOILER, wide / 2.0);
    // A door at either end, with a round light over it.
    for (e, turn) in [(-1.0, FRAC_PI_2), (1.0, -FRAC_PI_2)] {
        let end = door(
            [0.0, 0.02, -0.03],
            [0.86, 1.72],
            [Coat::Oxblood, Coat::Turquoise],
        );
        small.extend(carried(
            end,
            plus(middle, [e * long / 2.0, 0.0, 0.0]),
            quat_y(turn),
            1.0,
        ));
    }
    // The balustrade round the deck: crossed laths between turned posts.
    let deck = [HULL_L - 2.4, BOAT_X + 0.6];
    let mut rail = vec![
        rod(
            [0.0, 0.0, 0.0],
            [0.0, 0.92, 0.0],
            [0.040, 0.030],
            Coat::Cream,
        ),
        rod(
            [1.09, 0.0, 0.0],
            [1.09, 1.02, 0.0],
            [0.055, 0.040],
            Coat::Cream,
        ),
        rod(
            [1.09, 1.0, 0.0],
            [1.09, 1.10, 0.0],
            [0.055, 0.020],
            Coat::Gilt,
        ),
    ];
    for [from, to, z] in [
        [-1.07, 0.0, 0.0],
        [0.0, -1.07, 0.012],
        [0.0, 1.07, 0.0],
        [1.07, 0.0, 0.012],
    ] {
        rail.push(rod([from, 0.12, z], [to, 0.90, z], [0.022; 2], Coat::Cream));
    }
    let run = |long: f32, count: usize| {
        let mut side = along(rail.clone(), long, count);
        side.push(slab(
            [long + 0.02, 0.07, 0.10],
            [0.0, 0.93, 0.0],
            Coat::Oxblood,
        ));
        side.push(slab([long, 0.05, 0.06], [0.0, 0.12, 0.0], Coat::Cream));
        side
    };
    small.extend(both_sides(run(deck[0], 8), deck[1], BOILER, GUARD - 0.10));
    for (e, turn) in [(-1.0, FRAC_PI_2), (1.0, -FRAC_PI_2)] {
        // A hair lower than the sides, whose rails they meet at the corners.
        let at = [deck[1] + e * (deck[0] / 2.0 - 0.10), BOILER - 0.012, BOAT_Z];
        small.extend(carried(run(2.0 * GUARD - 0.24, 3), at, quat_y(turn), 1.0));
    }
    // The cabin's roof, a sunburst on its edge, the pilot house on it.
    let mut on_roof = Vec::new();
    let mut edge = vec![slab([10.72, 0.18, 0.05], [0.0, 0.015, 0.0], Coat::Oxblood)];
    let tooth = vec![cutout(
        &[
            [-0.29, 0.0],
            [0.29, 0.0],
            [0.25, -0.13],
            [0.11, -0.17],
            [0.0, -0.29],
            [-0.11, -0.17],
            [-0.25, -0.13],
        ],
        [0.0, -0.04, -0.03],
        Coat::Cream,
    )];
    edge.extend(along(tooth, 10.6, 18));
    edge.extend(sunburst(
        0.92,
        11,
        [0.0, 0.10, -0.02],
        [Coat::Mustard, Coat::Oxblood],
    ));
    on_roof.extend(both_sides(edge, x, TEXAS, wide / 2.0 + 0.36));
    on_roof.extend(pilot_house([x - 2.2, TEXAS + 0.06, BOAT_Z]));
    // Her bell, before the pilot house.
    let bell = [x - 4.3, TEXAS + 0.06, BOAT_Z];
    for e in [-1.0, 1.0] {
        on_roof.push(rod(
            plus(bell, [0.0, 0.0, e * 0.26]),
            plus(bell, [0.0, 0.72, e * 0.22]),
            [0.030; 2],
            Coat::Oxblood,
        ));
    }
    on_roof.push(rod(
        plus(bell, [0.0, 0.70, -0.24]),
        plus(bell, [0.0, 0.70, 0.24]),
        [0.030; 2],
        Coat::Oxblood,
    ));
    on_roof.push(rod(
        plus(bell, [0.0, 0.42, 0.0]),
        plus(bell, [0.0, 0.66, 0.0]),
        [0.15, 0.07],
        Coat::Brass,
    ));
    on_roof.push(rod(
        plus(bell, [0.0, 0.34, 0.0]),
        plus(bell, [0.0, 0.43, 0.0]),
        [0.19, 0.15],
        Coat::Brass,
    ));
    // A water cask aft and two skylights.
    for dx in [1.2, 3.0] {
        on_roof.push(slab(
            [1.10, 0.34, 0.90],
            [x + dx, TEXAS + 0.20, BOAT_Z],
            Coat::Cream,
        ));
        on_roof.push(slab(
            [0.94, 0.05, 0.74],
            [x + dx, TEXAS + 0.38, BOAT_Z],
            Coat::Stained,
        ));
    }
    let roof = firm(slab(
        [long + 0.7, 0.12, wide + 0.7],
        [x, TEXAS, BOAT_Z],
        Coat::RustyTin,
    ));
    parts.push(nest(roof, bind(on_roof)));
    // The stacks, stayed to one another, a star between them.
    let [sx, tall] = [BOAT_X - HULL_L / 2.0 + 3.2, 7.2];
    for e in [-1.0, 1.0] {
        parts.extend(stack([sx, BOILER, BOAT_Z + e * 1.3], tall));
    }
    for y in [5.3, 6.5] {
        small.push(rod(
            [sx, BOILER + y, BOAT_Z - 1.3],
            [sx, BOILER + y, BOAT_Z + 1.3],
            [0.030; 2],
            Coat::Iron,
        ));
    }
    for turn in [FRAC_PI_2, -FRAC_PI_2] {
        let mark = vec![
            cutout(
                &arc([0.52, 0.62], [0.0, 2.0 * PI], 24),
                [0.0, 0.0, -0.030],
                Coat::Oxblood,
            ),
            cutout(&star(0.55), [0.0, 0.0, -0.040], Coat::Gilt),
        ];
        small.extend(carried(mark, [sx, BOILER + 5.9, BOAT_Z], quat_y(turn), 1.0));
    }
    parts.extend(small);
    parts
}

/// The pennant on her jackstaff, a swallowtail that streams in the wind.
fn jackstaff(foot: [f32; 3]) -> Vec<Generator> {
    let top = plus(foot, [0.0, 4.6, 0.0]);
    let hub = drum(0.035, 0.52, 8, plus(top, [0.0, -0.32, 0.0]), Coat::Gilt);
    let at = hub.transform.translation.0;
    let mut cloth = Vec::new();
    for e in [-1.0, 1.0] {
        for (from, to, coat) in [(0.0, 0.62, Coat::RedCloth), (0.62, 1.60, Coat::White)] {
            let tail = to > 1.0;
            let mut sheet = vec![[from, 0.24], [to, if tail { 0.13 } else { 0.19 }]];
            if tail {
                sheet.push([to - 0.32, 0.0]);
            }
            sheet.push([to, if tail { -0.13 } else { -0.19 }]);
            sheet.push([from, -0.24]);
            let sheet: Vec<[f32; 2]> = sheet.into_iter().map(|[x, y]| [e * x, y]).collect();
            cloth.extend(carried(
                vec![cutout(&sheet, [0.0, 0.0, -0.004], coat)],
                at,
                quat_y(e * FRAC_PI_2),
                1.0,
            ));
        }
    }
    vec![
        rod(foot, top, [0.055, 0.030], Coat::Cream),
        boss([0.075; 3], [6, 10], top, Coat::Gilt),
        turning(hub, [0.0, 1.0, 0.0], vane([0.0, 0.0, 1.0]), cloth),
    ]
}

/// What stands on the main deck under the boiler deck: the engine cabin,
/// the boilers with a fire in them, the posts that carry all the rest.
fn main_deck() -> Vec<Generator> {
    let cabin = [BOAT_X + 1.6, MAIN, BOAT_Z];
    let mut parts = vec![firm(slab(
        [10.6, BOILER - 0.16 - MAIN, BEAM - 1.4],
        plus(cabin, [0.0, (BOILER - 0.16 - MAIN) / 2.0, 0.0]),
        Coat::Siding(CREAM),
    ))];
    // A bay of its side: a double door in red between two sashes.
    let mut bay = Vec::new();
    for e in [-1.0, 1.0] {
        bay.extend(door(
            [e * 0.44, 0.04, -0.03],
            [0.84, 1.84],
            [Coat::Oxblood, Coat::Turquoise],
        ));
        let at = [e * 1.75, 1.32, 0.0];
        bay.extend(casing(at, [0.70, 0.96], Coat::Turquoise));
        bay.push(slab(
            [0.72, 0.98, 0.04],
            plus(at, [0.0, 0.0, -0.012]),
            Coat::Candlelit,
        ));
        bay.push(slab(
            [0.045, 0.96, 0.05],
            plus(at, [0.0, 0.0, -0.022]),
            Coat::Cream,
        ));
        bay.push(slab(
            [0.70, 0.045, 0.044],
            plus(at, [0.0, 0.0, -0.022]),
            Coat::Cream,
        ));
    }
    bay.push(slab([1.96, 0.12, 0.12], [0.0, 1.96, -0.03], Coat::Cream));
    let mut small = both_sides(along(bay, 10.2, 2), cabin[0], MAIN, (BEAM - 1.4) / 2.0);
    // Posts along the guards, sawn brackets at their heads.
    let tall = BOILER - 0.16 - MAIN;
    let mut bay = vec![
        slab([0.19, 0.10, 0.19], [0.0, 0.05, 0.0], Coat::Oxblood),
        slab([0.15, 0.75, 0.15], [0.0, 0.47, 0.0], Coat::Cream),
        drum(0.088, 0.05, 14, [0.0, 0.87, 0.0], Coat::Oxblood),
        rod(
            [0.0, 0.85, 0.0],
            [0.0, tall - 0.50, 0.0],
            [0.070, 0.050],
            Coat::Cream,
        ),
        slab([0.15, 0.55, 0.15], [0.0, tall - 0.27, 0.0], Coat::Cream),
    ];
    for e in [-1.0, 1.0] {
        bay.push(fretwork(
            [e * 0.075, tall, 0.0],
            [0.66, 0.60],
            e,
            Coat::Cream,
        ));
    }
    bay.push(slab(
        [2.20, 0.10, 0.10],
        [0.0, tall - 0.05, 0.02],
        Coat::Cream,
    ));
    small.extend(both_sides(
        along(bay, 17.6, 8),
        BOAT_X + 0.6,
        MAIN,
        GUARD - 0.16,
    ));
    // Two boilers forward, their doors to the bow.
    for e in [-1.0, 1.0] {
        let at = [BOAT_X - 5.6, MAIN + 0.86, BOAT_Z + e * 0.72];
        let lay = |from: f32, to: f32, r: f32, coat: Coat| {
            rod(
                plus(at, [from, 0.0, 0.0]),
                plus(at, [to, 0.0, 0.0]),
                [r; 2],
                coat,
            )
        };
        small.push(lay(-1.5, 1.8, 0.58, Coat::Iron));
        for x in [-1.1, 0.0, 1.1] {
            small.push(lay(x - 0.05, x + 0.05, 0.605, Coat::Brass));
        }
        small.push(slab(
            [0.40, 0.44, 1.10],
            plus(at, [-1.1, -0.64, 0.0]),
            Coat::Oxblood,
        ));
        small.push(slab(
            [0.40, 0.44, 1.10],
            plus(at, [1.1, -0.64, 0.0]),
            Coat::Oxblood,
        ));
        small.push(slab(
            [0.05, 0.40, 0.46],
            plus(at, [-1.51, -0.18, 0.0]),
            Coat::Candlelit,
        ));
        small.push(slab(
            [0.05, 0.54, 0.08],
            plus(at, [-1.53, -0.18, 0.0]),
            Coat::Iron,
        ));
        small.push(rod(
            plus(at, [-0.8, 0.5, 0.0]),
            plus(at, [-0.8, 1.6, 0.58 * e]),
            [0.22; 2],
            Coat::Iron,
        ));
    }
    // The stair up to the boiler deck, from the bow.
    for i in 0..7 {
        let t = (i as f32 + 0.5) / 7.0;
        small.push(slab(
            [0.34, 0.05, 1.5],
            [BOAT_X - 9.6 + 1.9 * t, MAIN + tall * t, BOAT_Z],
            Coat::Raw,
        ));
    }
    for e in [-1.0, 1.0] {
        let z = BOAT_Z + e * 0.78;
        let foot = [BOAT_X - 9.6, MAIN, z];
        let head = [BOAT_X - 7.7, MAIN + tall, z];
        small.push(rod(foot, head, [0.060; 2], Coat::Cream));
        small.push(rod(
            plus(foot, [0.0, 0.9, 0.0]),
            plus(head, [-0.2, 0.7, 0.0]),
            [0.035; 2],
            Coat::Oxblood,
        ));
        small.push(rod(
            foot,
            plus(foot, [0.0, 0.98, 0.0]),
            [0.055; 2],
            Coat::Cream,
        ));
    }
    // The capstan and a coil of rope in the bows.
    let cap = [BOAT_X - 8.6, MAIN, BOAT_Z - 1.9];
    small.push(rod(
        cap,
        plus(cap, [0.0, 0.62, 0.0]),
        [0.24, 0.16],
        Coat::Walnut,
    ));
    small.push(drum(
        0.27,
        0.12,
        14,
        plus(cap, [0.0, 0.66, 0.0]),
        Coat::Iron,
    ));
    for (i, r) in [0.34, 0.30, 0.33].into_iter().enumerate() {
        small.push(drum(
            r,
            0.07,
            16,
            [cap[0] + 0.2, MAIN + 0.035 + 0.07 * i as f32, BOAT_Z + 1.9],
            Coat::Rope,
        ));
    }
    parts.extend(small);
    parts
}

/// The steamer on her ways.
fn steamer() -> Generator {
    let bow = 2.4;
    let body = HULL_L - bow;
    let hull_x = BOAT_X + bow / 2.0;
    let main = MAIN - 0.16;
    // The wedge turned over (its full face up and to the body) and swung to
    // run along X: the deck reaches out over a keel that stops short.
    let mut on_hull = vec![tipped(
        firm(prim(
            wedge(
                [BEAM - 0.04, HULL_D - 0.02, bow],
                Coat::Siding(CREAM).into(),
            ),
            [
                BOAT_X - HULL_L / 2.0 + bow / 2.0 + 0.02,
                WAYS_TOP + HULL_D / 2.0 - 0.01,
                BOAT_Z,
            ],
            id_quat(),
        )),
        quat_mul(quat_y(FRAC_PI_2), quat_x(PI)),
    )];
    on_hull.push(slab(
        [body + 0.04, 0.42, BEAM + 0.05],
        [hull_x, WAYS_TOP + 0.22, BOAT_Z],
        Coat::Oxblood,
    ));
    on_hull.push(slab(
        [body + 0.06, 0.09, BEAM + 0.12],
        [hull_x, WAYS_TOP + 0.46, BOAT_Z],
        Coat::Gilt,
    ));
    on_hull.push(slab(
        [body + 0.04, 0.20, BEAM + 0.16],
        [hull_x, main - 0.16, BOAT_Z],
        Coat::Turquoise,
    ));
    // The deck and the deck over it, each carrying what stands on it.
    let mut on_boiler = upper_works();
    let mut valance = Vec::new();
    let tooth = vec![cutout(
        &[
            [-0.32, 0.02],
            [0.32, 0.02],
            [0.28, -0.14],
            [0.12, -0.19],
            [0.0, -0.33],
            [-0.12, -0.19],
            [-0.28, -0.14],
        ],
        [0.0, 0.0, 0.0],
        Coat::Cream,
    )];
    valance.extend(along(tooth, HULL_L - 2.5, 28));
    on_boiler.extend(both_sides(
        valance,
        BOAT_X + 0.6,
        BOILER - 0.16,
        GUARD + 0.025,
    ));
    let boiler_deck = nest(
        firm(slab(
            [HULL_L - 2.4, 0.16, 2.0 * GUARD],
            [BOAT_X + 0.6, BOILER - 0.08, BOAT_Z],
            Coat::OldBoards(0.18),
        )),
        bind(on_boiler),
    );
    let mut on_main = main_deck();
    on_main.extend(jackstaff([BOAT_X - HULL_L / 2.0 + 0.25, MAIN, BOAT_Z]));
    // The wheel aft on two outrigger timbers, a rudder post behind.
    let stern = BOAT_X + HULL_L / 2.0;
    on_main.extend(stern_wheel([stern + 2.3, MAIN + 0.48, BOAT_Z]));
    let mut on_main = bind(on_main);
    for e in [-1.0, 1.0] {
        on_main.push(firm(slab(
            [4.2, 0.32, 0.24],
            [stern + 1.5, MAIN + 0.16, BOAT_Z + e * 2.45],
            Coat::Cream,
        )));
    }
    on_main.push(boiler_deck);
    on_hull.push(nest(
        firm(slab(
            [HULL_L + 0.4, 0.16, 2.0 * GUARD],
            [BOAT_X, MAIN - 0.08, BOAT_Z],
            Coat::OldBoards(0.18),
        )),
        on_main,
    ));
    nest(
        firm(slab(
            [body, HULL_D, BEAM],
            [hull_x, WAYS_TOP + HULL_D / 2.0, BOAT_Z],
            Coat::Siding(CREAM),
        )),
        on_hull,
    )
}

/// The ways: four cradles across her beam, and shores that prop her sides.
fn ways() -> Vec<Generator> {
    let mut parts = Vec::new();
    for k in 0..4 {
        let x = BOAT_X - 7.5 + 5.0 * k as f32;
        parts.push(firm(slab(
            [0.5, WAYS_TOP, BEAM + 2.2],
            [x, WAYS_TOP / 2.0, BOAT_Z],
            Coat::Silver,
        )));
    }
    for k in 0..3 {
        let x = BOAT_X - 5.0 + 5.0 * k as f32;
        for e in [-1.0, 1.0] {
            let z = |out: f32| BOAT_Z + e * (BEAM / 2.0 + out);
            parts.push(slab([0.40, 0.14, 0.40], [x, 0.20, z(1.0)], Coat::Raw));
            parts.push(rod(
                [x, 0.24, z(1.0)],
                [x, WAYS_TOP + 0.9, z(-0.04)],
                [0.11, 0.09],
                Coat::Raw,
            ));
        }
    }
    // What the shipwrights left: planks on two trestles, a pot of paint.
    for (i, y) in [0.62, 0.67, 0.72].into_iter().enumerate() {
        parts.push(tipped(
            slab(
                [3.2, 0.045, 0.24],
                [9.6, y, BOAT_Z - 1.6 + 0.05 * i as f32],
                Coat::Raw,
            ),
            quat_y(1.45 + 0.05 * i as f32),
        ));
    }
    for z in [-2.6, -0.7] {
        parts.push(slab(
            [0.9, 0.08, 0.12],
            [9.6, 0.56, BOAT_Z + z],
            Coat::Silver,
        ));
        for e in [-1.0, 1.0] {
            parts.push(rod(
                [9.6 + e * 0.42, 0.0, BOAT_Z + z],
                [9.6 + e * 0.30, 0.54, BOAT_Z + z],
                [0.035; 2],
                Coat::Silver,
            ));
        }
    }
    parts
}

/// One leaf of the shed's doors, its middle at the origin: pale rails and
/// two crosses.
fn leaf() -> Vec<Generator> {
    let mut parts = vec![slab([2.05, 2.90, 0.07], [0.0; 3], Coat::Oxblood)];
    for (size, x, y) in [
        ([1.76, 0.16, 0.046], 0.0, 1.375),
        ([1.76, 0.16, 0.046], 0.0, -1.375),
        ([0.17, 2.93, 0.050], 0.95, 0.0),
        ([0.17, 2.93, 0.050], -0.95, 0.0),
        ([1.76, 0.14, 0.046], 0.0, 0.0),
    ] {
        parts.push(slab(size, [x, y, -0.05], Coat::Cream));
    }
    // It hangs from its rail by two straps with rollers.
    for x in [-0.62, 0.62] {
        parts.push(slab([0.09, 0.42, 0.05], [x, 1.42, -0.055], Coat::Iron));
        parts.push(rod(
            [x, 1.65, -0.10],
            [x, 1.65, -0.03],
            [0.075; 2],
            Coat::Iron,
        ));
    }
    for [low, high] in [[0.08, 1.28], [-1.28, -0.08]] {
        for (e, wide) in [(-1.0, 0.050), (1.0, 0.046)] {
            parts.push(rod(
                [e * 0.86, low, -0.05],
                [-e * 0.86, high, -0.05],
                [wide; 2],
                Coat::Cream,
            ));
        }
    }
    bind(parts)
}

/// The line's board, its middle at the origin: a paddle wheel between stars
/// on two posts that stand behind it.
fn line_sign() -> Vec<Generator> {
    let mut parts = vec![
        slab([4.6, 1.10, 0.08], [0.0; 3], Coat::Oxblood),
        slab([4.4, 0.92, 0.08], [0.0, 0.0, -0.015], Coat::Cream),
        cutout(
            &arc([0.33, 0.42], [0.0, 2.0 * PI], 28),
            [0.0, 0.0, -0.075],
            Coat::Oxblood,
        ),
        cutout(
            &arc([0.0, 0.10], [0.0, 2.0 * PI], 12),
            [0.0, 0.0, -0.095],
            Coat::Gilt,
        ),
    ];
    for (i, turn) in turns(8).take(4) {
        let z = -0.075 + 0.0025 * i as f32;
        let spoke = vec![slab([0.05, 0.80, 0.02], [0.0, 0.0, z], Coat::Oxblood)];
        parts.extend(carried(spoke, [0.0; 3], quat_z(turn), 1.0));
    }
    for e in [-1.0, 1.0] {
        parts.push(cutout(&star(0.26), [e * 1.05, 0.0, -0.075], Coat::Gilt));
        parts.push(cutout(&star(0.17), [e * 1.72, 0.0, -0.075], Coat::Oxblood));
        parts.push(slab(
            [0.12, 1.2, 0.30],
            [e * 1.9, -0.07, 0.16],
            Coat::Silver,
        ));
    }
    bind(parts)
}

/// The freight shed: red siding with pale boards, a door wide enough for a
/// dray to the river and one to the town, freight inside, the line's board
/// over both doors and a tin roof.
fn freight_shed() -> Generator {
    let [cx, cz] = [-5.0, 6.4];
    let [w, d, h] = [12.0, 6.6, 3.6];
    let front = cz - d / 2.0;
    let y = WHARF_TOP;
    let red = Coat::Siding(OXBLOOD);
    let wall = |size: [f32; 3], at: [f32; 3]| firm(slab(size, at, red));
    let [way, high] = [4.0, 3.0];
    let side = (w - way) / 2.0;
    let mut parts = vec![
        wall([w, h, 0.2], [cx, y + h / 2.0, cz + d / 2.0 - 0.1]),
        wall(
            [way, h - high, 0.2],
            [cx, y + (h + high) / 2.0, front + 0.1],
        ),
    ];
    let mut small = Vec::new();
    for e in [-1.0, 1.0] {
        parts.push(wall(
            [0.2, h, d - 0.4],
            [cx + e * (w / 2.0 - 0.1), y + h / 2.0, cz],
        ));
        parts.push(wall(
            [side, h, 0.2],
            [cx + e * (way / 2.0 + side / 2.0), y + h / 2.0, front + 0.1],
        ));
        // The leaves, slid open before the wall; shut on the town's side.
        small.extend(carried(
            leaf(),
            [cx + e * (way / 2.0 + 1.06), y + 1.5, front - 0.07],
            id_quat(),
            1.0,
        ));
        small.extend(carried(
            leaf(),
            [cx + e * 1.04, y + 1.5, front + d + 0.07],
            quat_y(PI),
            1.0,
        ));
        // A sash beyond the leaf, and boards on the corners.
        let mut sash = casing([0.0; 3], [0.80, 1.10], Coat::Cream);
        sash.extend([
            slab([0.82, 1.12, 0.04], [0.0, 0.0, -0.012], Coat::Candlelit),
            slab([0.05, 1.10, 0.05], [0.0, 0.0, -0.022], Coat::Cream),
            slab([0.80, 0.05, 0.044], [0.0, 0.0, -0.022], Coat::Cream),
        ]);
        let x = cx + e * (w / 2.0 - 0.92);
        small.extend(carried(sash.clone(), [x, y + 1.95, front], id_quat(), 1.0));
        let x = cx + e * (w / 2.0 - 1.9);
        small.extend(carried(sash, [x, y + 1.95, front + d], quat_y(PI), 1.0));
        for z in [front, front + d] {
            small.push(slab(
                [0.26, h - 0.012, 0.26],
                [
                    cx + e * (w / 2.0 - 0.09),
                    y + h / 2.0,
                    z + (cz - z).signum() * 0.09,
                ],
                Coat::Cream,
            ));
        }
    }
    for z in [front - 0.06, front + d + 0.06] {
        small.push(slab([8.6, 0.10, 0.12], [cx, y + 3.10, z], Coat::Iron));
    }
    for (z, turn) in [(front - 0.44, 0.0), (front + d + 0.44, PI)] {
        small.extend(carried(
            line_sign(),
            [cx, y + h + 0.62, z],
            quat_y(turn),
            1.0,
        ));
    }
    let roof = Roof {
        over: [w, d],
        rise: 1.7,
        out: [0.4, 0.4],
        along_x: true,
        tiles: Coat::RustyTin,
        trim: Coat::Cream,
    };
    parts.push(roof.of([cx, y + h, cz]));
    parts.extend(roof.gables([cx, y + h, cz], 0.2, red));
    // Freight inside the door.
    small.extend(carried(
        crate_box([1.1, 1.0, 1.0]),
        [cx - 1.1, y + 0.05, cz + 0.4],
        quat_y(0.2),
        1.0,
    ));
    small.extend(carried(
        crate_box([0.9, 0.7, 0.8]),
        [cx - 1.0, y + 1.035, cz + 0.5],
        quat_y(-0.1),
        1.0,
    ));
    for (x, z) in [(0.6, 0.6), (1.25, 0.4), (0.95, 1.1)] {
        small.extend(carried(
            cask(0.31, 0.86, Coat::Raw, Coat::Walnut),
            [cx + x, y + 0.05, cz + z],
            id_quat(),
            1.0,
        ));
    }
    parts.extend(bind(small));
    nest(
        firm(slab(
            [w - 0.02, 0.06, d - 0.02],
            [cx, y + 0.03, cz],
            Coat::Walnut,
        )),
        parts,
    )
}

/// The jib crane at the river's edge, a bale swinging from its hook.
fn crane(at: [f32; 3]) -> Vec<Generator> {
    let on = |x: f32, y: f32, z: f32| plus(at, [x, y, z]);
    let tip = on(1.9, 3.95, -0.9);
    let mut small = vec![
        slab([0.80, 0.16, 0.80], on(0.0, 0.08, 0.0), Coat::Iron),
        rod(
            on(0.0, 0.1, 0.0),
            on(0.0, 4.4, 0.0),
            [0.17, 0.13],
            Coat::Raw,
        ),
        rod(on(0.05, 0.9, -0.02), tip, [0.10, 0.08], Coat::Raw),
        rod(
            on(0.0, 4.35, 0.0),
            plus(tip, [0.0, 0.05, 0.0]),
            [0.030; 2],
            Coat::Iron,
        ),
        drum(0.20, 0.10, 14, on(0.0, 4.42, 0.0), Coat::Oxblood),
        drum(0.20, 0.10, 14, on(0.0, 0.98, 0.0), Coat::Iron),
        // The drum with its crank, the rope up and out.
        rod(
            on(-0.36, 1.35, 0.26),
            on(0.36, 1.35, 0.26),
            [0.13; 2],
            Coat::Rope,
        ),
        rod(
            on(-0.52, 1.35, 0.26),
            on(0.52, 1.35, 0.26),
            [0.035; 2],
            Coat::Iron,
        ),
        rod(
            on(0.52, 1.35, 0.26),
            on(0.52, 1.72, 0.26),
            [0.028; 2],
            Coat::Iron,
        ),
        rod(
            on(0.52, 1.70, 0.26),
            on(0.74, 1.70, 0.26),
            [0.032; 2],
            Coat::Raw,
        ),
        rod(
            on(0.0, 1.42, 0.38),
            on(0.0, 4.35, 0.16),
            [0.018; 2],
            Coat::Rope,
        ),
        rod(
            on(0.0, 4.50, 0.0),
            plus(tip, [0.0, 0.16, 0.0]),
            [0.018; 2],
            Coat::Rope,
        ),
    ];
    small.push(rod(
        plus(tip, [-0.06, 0.08, 0.03]),
        plus(tip, [0.06, 0.08, -0.03]),
        [0.13; 2],
        Coat::Iron,
    ));
    let mut parts = vec![firm(drum(0.14, 2.2, 8, on(0.0, 1.1, 0.0), Coat::Raw))];
    parts.extend(small);
    let mut load = vec![
        rod(tip, plus(tip, [0.0, -1.30, 0.0]), [0.018; 2], Coat::Rope),
        rod(
            plus(tip, [0.0, -1.24, 0.0]),
            plus(tip, [0.0, -1.44, 0.0]),
            [0.055, 0.035],
            Coat::Iron,
        ),
    ];
    let bale: Vec<Generator> = carried(bale(), plus(tip, [0.0, -2.62, 0.0]), quat_y(0.6), 1.0)
        .into_iter()
        .map(|mut part| {
            if let Some(common) = part.kind.common_mut() {
                common.solid = false;
            }
            part
        })
        .collect();
    load.extend(bale);
    for e in [-1.0, 1.0] {
        load.push(rod(
            plus(tip, [0.0, -1.40, 0.0]),
            plus(tip, [e * 0.42, -1.90, -e * 0.28]),
            [0.014; 2],
            Coat::Rope,
        ));
    }
    let pin = boss([0.04; 3], [6, 8], tip, Coat::Iron);
    parts.push(turning(pin, [1.0, 0.0, 0.0], windblown(5.0), bind(load)));
    parts
}

/// The ticket booth: a turquoise box with a counter to the river, a lit
/// window, a roof of red scales with a gilt ball, and a bench beside it.
fn booth(at: [f32; 3]) -> Vec<Generator> {
    let mut parts = vec![
        firm(slab(
            [2.0, 1.02, 1.8],
            [0.0, 0.51, 0.0],
            Coat::Siding(TURQUOISE),
        )),
        firm(slab(
            [2.0, 1.28, 0.12],
            [0.0, 1.66, 0.84],
            Coat::Siding(TURQUOISE),
        )),
        slab([1.86, 0.98, 0.04], [0.0, 1.60, 0.755], Coat::Candlelit),
        slab([2.30, 0.07, 0.50], [0.0, 1.05, -0.92], Coat::Mustard),
        slab([2.16, 0.24, 0.10], [0.0, 2.18, -0.86], Coat::Oxblood),
        slab([2.12, 0.12, 1.92], [0.0, 0.06, 0.0], Coat::Oxblood),
        firm(prim(
            cuboid_tapered_xz(
                [2.70, 0.95, 2.50],
                [0.88, 0.88],
                Coat::Scales(OXBLOOD).into(),
            ),
            [0.0, 2.76, 0.0],
            id_quat(),
        )),
        slab([2.74, 0.10, 2.54], [0.0, 2.29, 0.0], Coat::Cream),
        boss([0.15; 3], [8, 12], [0.0, 3.34, 0.0], Coat::Gilt),
    ];
    for x in [-0.96, 0.96] {
        for z in [-0.86, 0.86] {
            parts.push(slab([0.13, 2.26, 0.13], [x, 1.13, z], Coat::Cream));
        }
        parts.push(fretwork(
            [x * 0.93, 2.08, -0.86],
            [0.42, 0.42],
            -x.signum(),
            Coat::Cream,
        ));
        parts.push(slab([0.06, 1.24, 1.60], [x, 1.64, 0.0], Coat::Cream));
        parts.push(slab(
            [0.62, 0.62, 0.03],
            [x * 0.5, 0.52, -0.905],
            Coat::Cream,
        ));
    }
    // A bench in the sun, a hat somebody left on it.
    for (y, z, tall, deep) in [(0.45, -0.72, 0.05, 0.40), (0.82, -0.48, 0.26, 0.05)] {
        parts.push(slab([1.70, tall, deep], [2.15, y, z], Coat::Mustard));
    }
    for x in [1.45, 2.85] {
        parts.push(slab([0.07, 0.94, 0.07], [x, 0.47, -0.50], Coat::Oxblood));
        parts.push(slab([0.07, 0.44, 0.07], [x, 0.22, -0.88], Coat::Oxblood));
    }
    parts.push(drum(0.21, 0.025, 16, [1.95, 0.49, -0.74], Coat::Walnut));
    parts.push(rod(
        [1.95, 0.49, -0.74],
        [1.95, 0.64, -0.74],
        [0.11, 0.09],
        Coat::Walnut,
    ));
    carried(parts, at, id_quat(), 1.0)
}

/// The wharf: a plank deck on piles with a fender along the river, the cargo
/// that waits on it, the crane, two lamps and the gangplank.
fn wharf() -> Generator {
    let t = 0.22;
    let [low, high] = WHARF_Z;
    let deck = firm(slab(
        [WHARF_HALF_X * 2.0, t, high - low],
        [0.0, WHARF_TOP - t / 2.0, (low + high) / 2.0],
        Coat::OldBoards(0.24),
    ));
    let mut parts = Vec::new();
    let mut small = Vec::new();
    let pile = WHARF_TOP - t;
    for z in [low + 0.4, (low + high) / 2.0, high - 0.4] {
        small.push(slab(
            [WHARF_HALF_X * 2.0 - 0.3, 0.24, 0.26],
            [0.0, pile - 0.11, z],
            Coat::Raw,
        ));
        for k in 0..6 {
            let x = -WHARF_HALF_X + 0.5 + k as f32 * (WHARF_HALF_X * 2.0 - 1.0) / 5.0;
            // The river's row stands up through the deck, to make fast to.
            let river = z < 0.0;
            let top = if river && k != 2 {
                WHARF_TOP + 0.62
            } else {
                pile + 0.02
            };
            let z = if river { low + 0.14 } else { z };
            small.push(rod([x, 0.0, z], [x, top, z], [0.20, 0.17], Coat::Silver));
            if top > WHARF_TOP {
                small.push(rod(
                    [x, top, z],
                    [x, top + 0.07, z],
                    [0.19, 0.10],
                    Coat::Oxblood,
                ));
                if k % 2 == 1 {
                    for y in [0.22, 0.28, 0.34] {
                        small.push(drum(0.205, 0.05, 12, [x, WHARF_TOP + y, z], Coat::Rope));
                    }
                }
            }
        }
    }
    parts.push(firm(slab(
        [WHARF_HALF_X * 2.0 + 0.2, 0.34, 0.20],
        [0.0, WHARF_TOP - 0.30, low - 0.10],
        Coat::Silver,
    )));
    // Cotton along the river's edge.
    let one = bale();
    for (x, y, z, turn) in [
        (2.0, 0.0, -1.6, 0.0),
        (3.7, 0.0, -1.6, 0.08),
        (5.4, 0.0, -1.5, -0.05),
        (2.8, 0.0, -0.3, 0.1),
        (4.6, 0.0, -0.3, -0.1),
        (3.7, 0.75, -1.0, 0.05),
    ] {
        let [fast, rest]: [Vec<Generator>; 2] = {
            let all = carried(one.clone(), [x, WHARF_TOP + y, z], quat_y(turn), 1.0);
            let mut all = all.into_iter();
            [all.by_ref().take(1).collect(), all.collect()]
        };
        parts.extend(fast);
        small.extend(rest);
    }
    // Casks in a pyramid, crates, sacks, a traveller's trunk and hat box.
    for (x, y) in [
        (-0.64, 0.0),
        (0.0, 0.0),
        (0.64, 0.0),
        (-0.32, 0.535),
        (0.32, 0.535),
        (0.0, 1.07),
    ] {
        small.extend(carried(
            cask(0.31, 0.90, Coat::Raw, Coat::Walnut),
            [4.6 + x, WHARF_TOP + 0.31 + y, 3.3],
            quat_x(FRAC_PI_2),
            1.0,
        ));
    }
    for (x, y, z, size, turn) in [
        (-10.4, 0.0, -1.5, [1.1, 0.9, 0.9], 0.1),
        (-9.2, 0.0, -1.3, [0.9, 0.7, 0.8], -0.2),
        (-10.2, 0.9, -1.4, [0.8, 0.6, 0.7], 0.3),
        (10.8, 0.0, 1.6, [1.0, 0.8, 0.9], 0.2),
    ] {
        small.extend(carried(
            crate_box(size),
            [x, WHARF_TOP + y, z],
            quat_y(turn),
            1.0,
        ));
    }
    for (x, z, turn, tall) in [
        (8.3, 3.2, 0.1, 0.80),
        (8.9, 3.4, -0.3, 0.74),
        (8.6, 2.7, 0.6, 0.66),
    ] {
        small.extend(carried(
            sack(0.28, tall),
            [x, WHARF_TOP, z],
            quat_y(turn),
            1.0,
        ));
    }
    small.extend(luggage([-3.0, WHARF_TOP, -1.4]));
    let booth = booth([8.0, WHARF_TOP, 7.0]);
    for part in booth {
        let solid = part.kind.common().is_some_and(|common| common.solid);
        if solid {
            parts.push(part)
        } else {
            small.push(part)
        }
    }
    parts.extend(crane([8.6, WHARF_TOP, -1.5]));
    // Lamps at the head of the landing.
    for x in [-0.6, 11.5] {
        let post = [x, WHARF_TOP, low + 0.62];
        small.extend(carried(
            turned_post(2.9, 0.17, [Coat::Turquoise, Coat::Cream]),
            post,
            id_quat(),
            1.0,
        ));
        small.push(boss(
            [0.09; 3],
            [6, 10],
            plus(post, [0.0, 2.96, 0.0]),
            Coat::Gilt,
        ));
        let tip = plus(post, [0.0, 2.72, -0.62]);
        small.extend(arm(plus(post, [0.0, 2.72, -0.06]), tip));
        small.extend(lantern(tip, 0.10, Some(2.4)));
    }
    // The gangplank from the wharf down to her guard, cleats across it.
    let from = [-6.0, WHARF_TOP + 0.02, low + 0.8];
    let to = [-6.0, MAIN + 0.05, BOAT_Z + GUARD - 0.5];
    let slope = (to[1] - from[1]).atan2(from[2] - to[2]);
    let long = (to[1] - from[1]).hypot(from[2] - to[2]);
    let middle = [0, 1, 2].map(|k| (from[k] + to[k]) / 2.0);
    parts.push(firm(tipped(
        slab([1.2, 0.09, long], middle, Coat::Boards(0.24)),
        quat_x(slope),
    )));
    for i in 0..6 {
        let t = (i as f32 + 0.5) / 6.0;
        let at = [0, 1, 2].map(|k| from[k] + (to[k] - from[k]) * t);
        small.push(tipped(
            slab([1.1, 0.05, 0.06], plus(at, [0.0, 0.06, 0.0]), Coat::Raw),
            quat_x(slope),
        ));
    }
    small.extend(crow([11.5, WHARF_TOP - 0.01, 4.6], 2.4));
    parts.extend(bind(small));
    nest(deck, parts)
}

/// A trunk with brass corners, a carpet bag and a hat box, waiting to go
/// aboard.
fn luggage(at: [f32; 3]) -> Vec<Generator> {
    let mut parts = vec![
        slab([0.95, 0.44, 0.52], [0.0, 0.24, 0.0], Coat::Leather),
        slab([0.97, 0.05, 0.54], [0.0, 0.47, 0.0], Coat::Brass),
        rod(
            [-0.470, 0.46, 0.0],
            [0.470, 0.46, 0.0],
            [0.255; 2],
            Coat::Leather,
        ),
        drum(0.23, 0.30, 16, [0.82, 0.15, 0.05], Coat::Mustard),
        drum(0.245, 0.06, 16, [0.82, 0.31, 0.05], Coat::Oxblood),
        slab([0.52, 0.32, 0.20], [-0.90, 0.16, 0.10], Coat::RedCloth),
        slab([0.42, 0.10, 0.16], [-0.90, 0.36, 0.10], Coat::Saddle),
        rod(
            [-1.00, 0.40, 0.10],
            [-1.00, 0.50, 0.10],
            [0.014; 2],
            Coat::Leather,
        ),
        rod(
            [-0.80, 0.40, 0.10],
            [-0.80, 0.50, 0.10],
            [0.014; 2],
            Coat::Leather,
        ),
        rod(
            [-1.00, 0.50, 0.10],
            [-0.80, 0.50, 0.10],
            [0.018; 2],
            Coat::Leather,
        ),
    ];
    for x in [-0.33, 0.33] {
        parts.push(rod(
            [x - 0.03, 0.46, 0.0],
            [x + 0.03, 0.46, 0.0],
            [0.265; 2],
            Coat::Brass,
        ));
        parts.push(slab([0.06, 0.45, 0.552], [x, 0.235, 0.0], Coat::Brass));
    }
    carried(bind(parts), at, quat_y(-FRAC_PI_4 * 0.4), 1.0)
}

fn build_tree() -> Generator {
    let mut root = footing(28.4, 21.8, [0.0, -0.3], CLEARANCE);
    for part in bind(ways()) {
        attach(&mut root, part);
    }
    attach(&mut root, steamer());
    attach(&mut root, wharf());
    attach(&mut root, freight_shed());
    for part in bind(carried(bale(), [-12.6, 0.10, -10.2], quat_y(0.3), 1.0)) {
        attach(&mut root, part);
    }
    attach(&mut root, fx::dust_drift([0.0, 0.5, 3.0], 0x21_7E12));
    root
}
