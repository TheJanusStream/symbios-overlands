//! Windmill - a Rural/Farmland secondary that leads on a crest (#972). A
//! small smock mill: eight boarded sides in buttermilk on a drum of
//! fieldstone, a gallery round it, and four lattice sails whose canvas has
//! been patched so often that they are quilts.
//!
//! The cap turns on the tower's axis until its tail board points downwind
//! and the sails face into the room's wind; the sails turn on their shaft.
//! At every heading they clear the tower, the gallery's rail and a visitor's
//! head. Nothing that turns is solid.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    bind, bind_walls, carried, cut_round, firm, footing_disc, id_quat, nest, quat_y, quat_z, slab,
    steady, tipped, turning, turns, vane,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::beasts::{Goose, goose};
use super::carpentry::{Bracing, Roof, Window, leaf, rod, stood};
use super::coats::{Coat, GREY, MILK, SLATE};
use super::fx;
use super::quilts::{Block, Hex};
use super::yard::dry_wall;

pub struct Windmill;

impl CatalogueEntry for Windmill {
    fn slug(&self) -> &'static str {
        "windmill"
    }
    fn name(&self) -> &'static str {
        "Windmill"
    }
    fn description(&self) -> &'static str {
        "Little shingled smock mill, its four sails patched like quilts, turning into the wind over a gallery."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::RuralFarmland]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FARM_BAND
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }

    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 32.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The stone drum's top, the gallery's floor, the smock's top.
const DRUM: f32 = 2.15;
const DECK: f32 = 2.35;
const CURB: f32 = 7.55;
/// The smock's own top, up in the curb.
const SMOCK: f32 = CURB + 0.03;
/// The smock's half width at its foot and its head, corner to axis.
const WIDE: [f32; 2] = [1.95, 1.28];
const DECK_OUT: f32 = 2.92;
/// The sails' shaft: how high, how far before the tower's axis the sails
/// turn, and how long a sail is.
const HUB: f32 = 8.20;
const SAIL_Z: f32 = -2.02;
const SAIL: f32 = 4.25;

/// The smock's half width at `y`, over a flat side.
fn half_at(y: f32) -> f32 {
    let t = (y - DRUM) / (SMOCK - DRUM);
    (WIDE[0] + (WIDE[1] - WIDE[0]) * t) * 0.924
}

/// One sail up from the origin: a stock, its laths, four patches of canvas,
/// the last one a quilt square.
fn sail(coats: [Coat; 4]) -> Vec<Generator> {
    let mut parts = vec![
        rod([0.0; 3], [0.0, SAIL, 0.0], [0.075, 0.040], Coat::Oak),
        slab(
            [0.045, SAIL - 0.75, 0.035],
            [-0.98, SAIL / 2.0 + 0.36, 0.02],
            Coat::Oak,
        ),
        slab(
            [0.040, SAIL - 0.75, 0.030],
            [-0.50, SAIL / 2.0 + 0.36, 0.024],
            Coat::Oak,
        ),
        slab(
            [0.20, SAIL - 0.80, 0.030],
            [0.145, SAIL / 2.0 + 0.36, 0.010],
            Coat::Milk,
        ),
    ];
    let from = 0.80;
    let step = (SAIL - from - 0.03) / 4.0;
    for i in 0..=8 {
        let y = from + step * i as f32 / 2.0;
        parts.push(slab(
            [1.18, 0.040, 0.026],
            [-0.42, y, 0.034 + 0.002 * (i % 2) as f32],
            Coat::Oak,
        ));
    }
    for (i, coat) in coats.into_iter().enumerate() {
        let y = from + step * (i as f32 + 0.5);
        let z = -0.010 - 0.003 * (i % 2) as f32;
        parts.push(slab([0.90, step - 0.035, 0.018], [-0.515, y, z], coat));
        // Its stitches, and a mend on every second one.
        if i % 2 == 0 {
            parts.push(slab(
                [0.26, 0.24, 0.010],
                [-0.68, y - 0.14, z - 0.013],
                Coat::Linen,
            ));
        }
    }
    parts.extend(carried(
        Block::Pinwheel.sewn(0.35, [Coat::Red, Coat::Indigo, Coat::Gold]),
        [-0.515, from + step * 3.5, -0.024],
        id_quat(),
        1.0,
    ));
    // Set to the wind.
    carried(parts, [0.0; 3], quat_y(-0.17), 1.0)
}

/// The cap and all that turns with it.
fn head() -> Generator {
    let y = CURB + 0.05;
    let roof = Roof {
        line: &[[0.0, 1.42], [0.72, 1.10], [1.24, 0.34], [1.56, 0.02]],
        long: 2.60,
        out: 0.18,
        tiles: Coat::Scales(SLATE),
        trim: Coat::Milk,
    };
    let mut parts = vec![roof.of([0.0, y + 0.14, 0.0])];
    let [front, back] = roof.gables([0.0, y + 0.14, 0.0], 1.18, 0.12, Coat::Red);
    parts.extend(front);
    parts.extend(back);
    parts.extend(bind(Hex::Rosette.sign(
        0.36,
        [0.0, y + 0.62, 1.335],
        [Coat::Milk, Coat::Indigo],
        [Coat::Gold, Coat::Milk, Coat::Red],
    )));
    // The tail: two booms and a board that keeps the sails in the wind.
    let mut tail = vec![
        rod(
            [0.0, HUB - 0.02, 1.0],
            [0.0, HUB + 0.35, 3.35],
            [0.070, 0.045],
            Coat::Oak,
        ),
        rod(
            [0.0, y + 0.10, 1.2],
            [0.0, HUB + 0.12, 2.55],
            [0.045, 0.035],
            Coat::Oak,
        ),
        slab([0.05, 1.10, 1.10], [0.0, HUB + 0.42, 3.55], Coat::Indigo),
        slab([0.07, 0.09, 1.18], [0.0, HUB + 1.00, 3.55], Coat::Gold),
        slab([0.07, 0.09, 1.18], [0.0, HUB - 0.15, 3.55], Coat::Gold),
    ];
    for yaw in [90.0f32, -90.0] {
        let star = Block::EightStar.sewn(0.46, [Coat::Gold, Coat::Red, Coat::Milk]);
        let side = if yaw > 0.0 { -0.025 } else { 0.025 };
        tail.extend(stood(star, [side, HUB + 0.42, 3.55], yaw));
    }
    let mut tail = bind(tail);
    if let Some(first) = tail.first_mut() {
        first.audio = fx::windmill_creak();
    }
    parts.extend(tail);
    let sails = [
        [Coat::Milk, Coat::Red, Coat::Milk, Coat::Milk],
        [Coat::Gold, Coat::Milk, Coat::Indigo, Coat::Milk],
        [Coat::Milk, Coat::Indigo, Coat::Gold, Coat::Milk],
        [Coat::Red, Coat::Milk, Coat::Milk, Coat::Milk],
    ];
    let mut wheel = Vec::new();
    for (i, coats) in sails.into_iter().enumerate() {
        // Neighbouring stocks cross in the hub, one before the other.
        let at = [0.0, HUB, SAIL_Z - 0.05 * (i % 2) as f32];
        wheel.extend(carried(
            sail(coats),
            at,
            quat_z(FRAC_PI_2 * i as f32 + 0.35),
            1.0,
        ));
    }
    wheel.push(rod(
        [0.0, HUB, -1.2],
        [0.0, HUB, SAIL_Z - 0.16],
        [0.16; 2],
        Coat::Iron,
    ));
    wheel.push(rod(
        [0.0, HUB, SAIL_Z - 0.14],
        [0.0, HUB, SAIL_Z - 0.34],
        [0.20, 0.05],
        Coat::Copper,
    ));
    let hub = slab([0.24, 0.24, 0.30], [0.0, HUB, SAIL_Z + 0.02], Coat::Oak);
    parts.push(turning(hub, [0.0, 0.0, 1.0], steady(-20.0), bind(wheel)));
    let drum = cut_round(
        &[(0.0, 0.0), (1.36, 0.0), (1.36, 0.22), (0.0, 0.22)],
        16,
        [0.0, y - 0.04, 0.0],
        Coat::Red,
    );
    turning(
        loose(drum),
        [0.0, 1.0, 0.0],
        vane([0.0, 0.0, 1.0]),
        parts.into_iter().map(loose).collect(),
    )
}

/// `part` and all on it without colliders: what turns stops nobody.
fn loose(mut part: Generator) -> Generator {
    if let Some(common) = part.kind.common_mut() {
        common.solid = false;
    }
    if let crate::pds::GeneratorKind::Shape { solid_meshes, .. } = &mut part.kind {
        *solid_meshes = vec!["None".to_string()];
    }
    part.children = part.children.into_iter().map(loose).collect();
    part
}

/// The gallery: boards on struts, a rail with a cross in every bay.
fn gallery() -> Vec<Generator> {
    let mut parts = vec![firm(cut_round(
        &[
            (1.50, DECK - 0.09),
            (DECK_OUT, DECK - 0.09),
            (DECK_OUT, DECK),
            (1.50, DECK),
        ],
        16,
        [0.0; 3],
        Coat::Boards(GREY, 0.16),
    ))];
    let mut small = Vec::new();
    let on = |turn: f32, out: f32, y: f32| crate::catalogue::items::util::round(turn, out, y);
    let rail = DECK_OUT - 0.10;
    for (i, turn) in turns(16) {
        let next = turn + TAU / 16.0;
        small.push(rod(
            on(turn, rail, DECK - 0.02),
            on(turn, rail, DECK + 0.98),
            [0.036, 0.030],
            Coat::Milk,
        ));
        for y in [0.94, 0.12] {
            small.push(rod(
                on(turn, rail, DECK + y),
                on(next, rail, DECK + y),
                [0.026; 2],
                Coat::Milk,
            ));
        }
        small.push(rod(
            on(turn, rail, DECK + 0.14),
            on(next, rail, DECK + 0.92),
            [0.016; 2],
            Coat::Milk,
        ));
        small.push(rod(
            on(next, rail - 0.012, DECK + 0.14),
            on(turn, rail - 0.012, DECK + 0.92),
            [0.016; 2],
            Coat::Milk,
        ));
        if i % 2 == 0 {
            small.push(rod(
                on(turn + 0.2, 2.02, 1.05),
                on(turn + 0.2, DECK_OUT - 0.22, DECK - 0.06),
                [0.055, 0.045],
                Coat::Oak,
            ));
        }
    }
    parts.extend(bind(small));
    parts
}

fn build_tree() -> Generator {
    let root = firm(cut_round(
        &[
            (0.0, 0.0),
            (2.28, 0.0),
            (2.10, DRUM - 0.12),
            (2.10, DRUM),
            (0.0, DRUM),
        ],
        20,
        [0.0; 3],
        Coat::Fieldstone,
    ));
    let mut parts = vec![footing_disc(2.34, 5.0)];
    // The smock: eight sides that lean in, one of them square to the front, a
    // red board up every corner.
    let corner = TAU / 16.0;
    let smock = cut_round(
        &[
            (0.0, DRUM - 0.05),
            (WIDE[0], DRUM - 0.05),
            (WIDE[1], SMOCK),
            (0.0, SMOCK),
        ],
        8,
        [0.0; 3],
        Coat::Lap(MILK),
    );
    parts.push(firm(tipped(smock, quat_y(corner))));
    let mut trim = Vec::new();
    for (_, turn) in turns(8) {
        let on = |out: f32, y: f32| crate::catalogue::items::util::round(turn + corner, out, y);
        trim.push(rod(
            on(WIDE[0] - 0.01, DECK),
            on(WIDE[1] - 0.01, CURB),
            [0.085, 0.070],
            Coat::Red,
        ));
    }
    parts.extend(bind(trim));
    parts.push(cut_round(
        &[
            (0.9, CURB - 0.20),
            (1.40, CURB - 0.16),
            (1.40, CURB),
            (0.9, CURB),
        ],
        16,
        [0.0; 3],
        Coat::Red,
    ));
    parts.extend(gallery());
    // A window on three sides over the gallery, and the gallery's own door.
    let window = Window {
        size: [0.62, 0.86],
        panes: [2, 4],
        trim: Coat::Milk,
        shutters: Some(Coat::Indigo),
        curtains: None,
    };
    let lean = ((WIDE[0] - WIDE[1]) * 0.924 / (SMOCK - DRUM)).atan();
    let mut openings = Vec::new();
    for (yaw, y) in [
        (45.0f32, 5.6),
        (-45.0, 4.7),
        (135.0, 5.6),
        (-135.0, 4.9),
        (0.0, 6.3),
    ] {
        let shown = Window {
            shutters: if y < 5.8 { window.shutters } else { None },
            ..window
        };
        let tilted = carried(
            shown.of([0.0; 3], -0.005),
            [0.0, y, -half_at(y) - 0.012],
            crate::catalogue::items::util::quat_x(lean),
            1.0,
        );
        openings.extend(stood(tilted, [0.0; 3], yaw));
    }
    let door = carried(
        leaf([0.86, 1.86], [0.0; 3], Bracing::Zed, Coat::Red, Coat::Milk),
        [0.0, DECK, -half_at(DECK) - 0.02],
        crate::catalogue::items::util::quat_x(lean),
        1.0,
    );
    openings.extend(door);
    parts.extend(bind(openings));
    // The door to the stones below, a hex star over it.
    let low = -2.22;
    let mut foot = vec![
        slab([1.30, 1.96, 0.22], [0.0, 0.97, low + 0.12], Coat::PaleStone),
        firm(slab(
            [1.7, 0.16, 0.9],
            [0.0, 0.06, low - 0.42],
            Coat::PaleStone,
        )),
    ];
    foot.extend(leaf(
        [1.02, 1.74],
        [0.0, 0.12, low - 0.02],
        Bracing::Zed,
        Coat::Indigo,
        Coat::Milk,
    ));
    parts.extend(bind_walls(foot));
    // A millstone set against the drum, sacks, a dry wall, the geese.
    let mut stone = cut_round(
        &[
            (0.10, -0.10),
            (0.58, -0.10),
            (0.62, -0.06),
            (0.62, 0.06),
            (0.58, 0.10),
            (0.10, 0.10),
        ],
        22,
        [0.0; 3],
        Coat::PaleStone,
    );
    stone.transform.rotation = crate::catalogue::items::util::quat_x(FRAC_PI_2 - 0.18);
    parts.extend(stood(vec![firm(stone)], [-1.62, 0.60, -1.86], 38.0));
    parts.extend(dry_wall([1.95, -1.55], [4.05, -2.55], [0.62, 0.42], 4));
    parts.extend(dry_wall([4.15, -2.35], [4.45, -0.35], [0.58, 0.42], 9));
    parts.extend(stood(goose(Goose::Watching), [2.55, 0.0, -2.95], 30.0));
    parts.extend(stood(goose(Goose::Grazing), [3.35, 0.0, -1.35], -60.0));
    let bed = Garden::new(0x3111).all([
        (Plant::Hollyhock(1.7), [2.30, 0.0, -1.05], -60.0),
        (Plant::Hollyhock(1.4), [2.45, 0.0, -0.55], -80.0),
        (Plant::Sunflower(1.9), [-2.42, 0.0, -0.75], 60.0),
        (Plant::Sunflower(1.6), [-2.55, 0.0, -0.15], 80.0),
        (Plant::Wheat(0.85), [2.65, 0.0, -1.75], 0.0),
        (Plant::Wheat(0.80), [-2.25, 0.0, 1.25], 0.0),
        (Plant::Wheat(0.90), [0.55, 0.0, 2.55], 40.0),
        (Plant::Tuft(0.70), [-0.45, 0.0, 2.50], 0.0),
        (Plant::Tuft(0.60), [1.25, 0.0, -2.20], 0.0),
        (Plant::Tuft(0.60), [3.90, 0.0, -0.75], 0.0),
        (Plant::Tuft(0.55), [-1.05, 0.0, -2.42], 30.0),
        (Plant::Gourd(0.40), [1.00, 0.0, -2.50], 0.0),
        (Plant::Gourd(0.32), [1.32, 0.0, -2.62], 70.0),
    ]);
    parts.push(bed.grown());
    parts.push(head());
    nest(root, bind(parts))
}
