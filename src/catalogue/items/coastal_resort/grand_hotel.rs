//! Grand hotel - the resort's landmark and its lit hero (#972): the wedding
//! cake of the season of 1925. A rotunda swells out of a shell-pink front,
//! three storeys round, an arcade of scalloped arches at its foot and a
//! turquoise dome as high as a house on its head; wings with a tiled mansard
//! run to a domed turret at either end. All that is not pink is white: urns
//! and balusters along every edge, tongues under every cornice. By night the
//! ribs of the dome and the rim of the rotunda are strung with bulbs.
//!
//! Its back has a stair tower with a dome of its own, balconies and a
//! breakfast terrace. It looks to the water.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    battered, boss, cut_round, firm, footing, id_quat, limb, nest, plus, quat_x, quat_y, slab,
    turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::RESORT_BAND;
use super::beach::{canopy, flag, lamp_post, lemonade, palm, tub};
use super::coats::{CORAL, Coat, Hue, LEMON, TURQUOISE, WHITE};
use super::domes::{Kiosk, Swell, dome, fringe, lantern_room, ring};
use super::icing::{
    Arch, Awning, Head, Icing, balustrade, bound_firm, column, cornice, door, knob, rail, row,
    scallops, shell, steps, urn, window,
};

pub struct GrandHotel;

impl CatalogueEntry for GrandHotel {
    fn slug(&self) -> &'static str {
        "grand_hotel"
    }
    fn name(&self) -> &'static str {
        "Grand Hotel"
    }
    fn description(&self) -> &'static str {
        "A shell-pink palace by the sea: a domed rotunda over scalloped arches, wings and turrets."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CoastalResort]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        RESORT_BAND
    }
    fn site(&self) -> SitePreference {
        SitePreference::Shore
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 50.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const CLEARANCE: f32 = 15.0;
/// The terrace, and the floors over it: the salons, the first and the second
/// floor, and where the rotunda's walls end.
const TERRACE: f32 = 0.75;
const FIRST: f32 = 4.35;
const SECOND: f32 = 7.65;
const CROWN: f32 = 10.65;
/// The wings: half their length, their front and their back.
const HALF: f32 = 10.4;
const WALL: [f32; 2] = [0.2, 8.2];
/// The rotunda's middle on Z and its radius; the arcade's and the balcony's.
const BOW: f32 = -0.4;
const ROUND: f32 = 3.9;
const ARCADE: f32 = 5.0;
const BALCONY: f32 = 5.28;
/// The turrets at the front's ends.
const TURRET: f32 = 1.80;
/// The terrace's round front, and its straight one.
const APRON: f32 = 6.60;
const STRAND: f32 = -2.70;

const PINK: Coat = Coat::Stucco(Hue::Shell);
const CREAM: Coat = Coat::Stucco(Hue::White);

/// The bays of the rotunda, `n` to the round, the middle one to the front.
const BAYS: usize = 14;

fn bay(i: i32) -> f32 {
    TAU * i as f32 / BAYS as f32
}

/// The terrace with its steps and its white fence.
fn terrace() -> Vec<Generator> {
    let back = WALL[1] + 1.25;
    let wide = 2.0 * (HALF + 1.05);
    let mut parts = vec![
        firm(slab(
            [wide, TERRACE, back - STRAND],
            [0.0, TERRACE / 2.0 - 0.004, (back + STRAND) / 2.0],
            Coat::Terrace,
        )),
        firm(cut_round(
            &[(0.0, 0.0), (APRON, 0.0), (APRON, TERRACE), (0.0, TERRACE)],
            40,
            [0.0, 0.0, BOW],
            Coat::Terrace,
        )),
        footing(
            2.0 * HALF,
            back - STRAND - 1.0,
            [0.0, (back + STRAND) / 2.0],
            CLEARANCE,
        ),
        footing(8.4, 5.0, [0.0, BOW - 3.4], 6.0),
    ];
    // A white skirting hides the tiles' edge.
    let mut edge = Icing::new();
    for (long, at, yaw) in [
        (wide, [0.0, 0.0, back + 0.02], PI),
        (
            back - STRAND,
            [wide / 2.0 + 0.02, 0.0, (back + STRAND) / 2.0],
            -FRAC_PI_2,
        ),
        (
            back - STRAND,
            [-wide / 2.0 - 0.02, 0.0, (back + STRAND) / 2.0],
            FRAC_PI_2,
        ),
        (wide, [0.0, 0.0, STRAND - 0.02], 0.0),
    ] {
        let mut side = Icing::new();
        // The sides' run a hair under the others' at the corners.
        let under = if yaw.abs() < 3.0 && yaw != 0.0 {
            0.006
        } else {
            0.0
        };
        side.block(
            WHITE,
            [long + 0.05 - under, 0.60, 0.05],
            [0.0, 0.28 - under, 0.0],
        );
        side.block(
            WHITE,
            [long + 0.12 - under, 0.13, 0.12],
            [0.0, TERRACE - 0.090 - under, 0.0],
        );
        edge.set(&side, at, quat_y(yaw));
    }
    parts.push(edge.here());
    parts.push(cut_round(
        &[
            (APRON - 0.3, 0.012),
            (APRON + 0.04, 0.012),
            (APRON + 0.04, 0.58),
            (APRON + 0.10, 0.60),
            (APRON + 0.10, 0.72),
            (APRON - 0.3, 0.72),
        ],
        40,
        [0.0, 0.0, BOW],
        WHITE,
    ));
    parts.extend(steps(
        [0.0, TERRACE, BOW - APRON + 0.06],
        0.0,
        3.9,
        2,
        0.42,
        [CREAM, Coat::Paint(Hue::Cream)],
    ));
    parts.extend(steps(
        [5.6, TERRACE, back + 0.03],
        PI,
        2.4,
        2,
        0.40,
        [CREAM, Coat::Paint(Hue::Cream)],
    ));
    // Balustrades: round the apron, then straight on to the turrets.
    let mut fence = Icing::new();
    let r = APRON - 0.16;
    let sides = 20.0;
    let chord = 2.0 * r * (PI / sides).sin();
    let near = r * (PI / sides).cos();
    let one = balustrade(WHITE, chord - 0.18, 0.86, false);
    let mut post = Icing::new();
    post.block(WHITE, [0.26, 0.96, 0.26], [0.0, 0.47, 0.0]);
    post.block(WHITE, [0.34, 0.07, 0.34], [0.0, 0.96, 0.0]);
    let vase = urn(0.62, Some(CORAL));
    for e in [-1.0, 1.0] {
        for i in 2..5 {
            let yaw = -e * TAU * i as f32 / sides;
            let at = turned(quat_y(yaw), [0.0, TERRACE, -near]);
            let at = plus(at, [0.0, 0.0, BOW]);
            fence.set(&one, at, quat_y(yaw));
            parts.push(rail(chord, 0.86, at, yaw));
        }
        for i in 1..5 {
            let yaw = -e * TAU * (i as f32 + 0.5) / sides;
            let at = turned(quat_y(yaw), [0.0, TERRACE, -r]);
            fence.set(&post, plus(at, [0.0, 0.0, BOW]), quat_y(yaw));
            if i % 3 == 1 {
                fence.set(&vase, plus(at, [0.0, 0.99, BOW]), quat_y(yaw));
            }
        }
        let [x0, x1] = [6.42, HALF + 0.92];
        let long = x1 - x0;
        let at = [e * (x0 + x1) / 2.0, TERRACE, STRAND + 0.16];
        fence.set(&balustrade(WHITE, long, 0.86, true), at, id_quat());
        parts.push(rail(long, 0.86, at, 0.0));
        // The corner has one post, the side's end another.
        let deep = 2.2;
        let at = [e * (x1 - 0.11), TERRACE, STRAND + 0.16 + 0.08 + deep / 2.0];
        fence.set(&balustrade(WHITE, deep, 0.86, false), at, quat_y(FRAC_PI_2));
        fence.set(&post, plus(at, [0.0, 0.0, deep / 2.0]), id_quat());
        parts.push(rail(deep, 0.86, at, FRAC_PI_2));
    }
    parts.push(fence.here());
    parts
}

/// The wings: walls, cornice, mansard with its dormers.
fn wings() -> Vec<Generator> {
    let [deep, mid] = [WALL[1] - WALL[0], (WALL[0] + WALL[1]) / 2.0];
    let size = [2.0 * HALF, deep];
    let mut parts = vec![firm(slab(
        [size[0], SECOND - TERRACE + 0.1, size[1]],
        [0.0, (SECOND + TERRACE) / 2.0, mid],
        PINK,
    ))];
    let mut bands = Icing::new();
    for (y, high, out) in [(TERRACE + 0.28, 0.56, 0.05), (FIRST, 0.24, 0.10)] {
        bands.block(
            WHITE,
            [size[0] + 2.0 * out, high, size[1] + 2.0 * out],
            [0.0, y, mid],
        );
    }
    parts.push(bands.here());
    parts.extend(cornice(size, [0.0, SECOND - 0.10, mid], 0.34, 0.26));
    let eaves = SECOND + 0.34;
    let [high, lean] = [2.45, 1.15];
    parts.push(firm(battered(
        [size[0] + 0.10, high, size[1] + 0.10],
        [0.0, eaves, mid],
        [2.0 * lean / size[0], 2.0 * lean / size[1]],
        0.03,
        Coat::Scales(Hue::Aqua),
    )));
    // A tiled walk along its top behind a crest of foils.
    let top = eaves + high;
    let [tx, tz] = [size[0] - 2.0 * lean, size[1] - 2.0 * lean];
    let mut walk = Icing::new();
    walk.block(WHITE, [tx + 0.36, 0.16, tz + 0.36], [0.0, top + 0.03, mid]);
    let crest = {
        let mut one = Icing::new();
        one.sheet(
            WHITE,
            &super::icing::head_line(Head::Foils(3), 0.33, 0.18, 0.0)
                .into_iter()
                .chain([[-0.165, 0.0], [0.165, 0.0]])
                .collect::<Vec<_>>(),
            0.0,
        );
        one.set(&knob(Coat::Gold, 0.045), [0.0, 0.42, 0.0], id_quat());
        one
    };
    let along = row(&crest, 44, tx / 44.0);
    let across = row(&crest, 13, tz / 13.0);
    for e in [-1.0, 1.0] {
        walk.set(&along, [0.0, top + 0.10, mid + e * tz / 2.0], id_quat());
        walk.set(&across, [e * tx / 2.0, top + 0.10, mid], quat_y(FRAC_PI_2));
    }
    // Two parasols up there, as on the terrace.
    for (e, hue) in [(-1.0, Hue::Lemon), (1.0, Hue::Rose)] {
        let at = [e * 6.4, top + 0.12, mid + 0.35];
        walk.block(WHITE, [0.05, 2.30, 0.05], plus(at, [0.0, 1.14, 0.0]));
        let shade = canopy(
            0.98,
            0.40,
            12,
            0.16,
            [Coat::Cloth(hue), Coat::Cloth(Hue::White)],
        );
        parts.push(shade.part(plus(at, [0.0, 1.95, 0.0]), id_quat()));
    }
    parts.push(walk.here());
    parts.push(slab(
        [tx - 0.10, 0.05, tz - 0.10],
        [0.0, top + 0.105, mid],
        Coat::Terrace,
    ));
    // Dormers under scalloped hoods.
    let mut dormer = Icing::new();
    dormer.block(WHITE, [1.36, 1.42, 1.10], [0.0, 0.70, 0.56]);
    dormer.set(
        &window([0.78, 0.74], Head::Round, 2, None),
        [0.0, 0.24, 0.0],
        id_quat(),
    );
    let mut hood = super::icing::head_line(Head::Foils(5), 1.42, 1.36, 0.0);
    hood.push([-0.71, 1.30]);
    hood.push([0.71, 1.30]);
    for z in [-0.06, 0.02] {
        dormer.sheet(WHITE, &hood, z);
    }
    dormer.strap(
        TURQUOISE,
        &super::icing::head_line(Head::Foils(5), 1.42, 1.36, 0.02),
        [0.06; 2],
        0.14,
        -0.02,
    );
    dormer.set(
        &shell(0.30, 7, [CORAL, WHITE], Coat::Gold),
        [0.0, 1.52, -0.09],
        id_quat(),
    );
    let y = eaves + 0.06;
    let mut dormers = Icing::new();
    for x in [-7.1, -5.0, 5.0, 7.1] {
        dormers.set(&dormer, [x, y, WALL[0] + 0.06], id_quat());
    }
    for x in [-7.6, -4.6, 4.6, 7.6] {
        dormers.set(&dormer, [x, y, WALL[1] - 0.06], quat_y(PI));
    }
    for e in [-1.0, 1.0] {
        for z in [mid - 0.2, mid + 2.1] {
            dormers.set(&dormer, [e * (HALF - 0.06), y, z], quat_y(-e * FRAC_PI_2));
        }
    }
    parts.push(dormers.here());
    parts
}

/// The windows of the wings on every side, their balconies and awnings.
fn openings() -> Vec<Generator> {
    let salon = window([1.10, 1.92], Head::Round, 3, None);
    let shuttered = window([0.92, 1.50], Head::Round, 3, Some(TURQUOISE));
    let awning = |wide: f32, coats: [Coat; 2]| {
        Awning {
            wide,
            out: 1.05,
            fall: 0.52,
            skirt: 0.20,
            stripes: 7,
            coats,
        }
        .draw()
    };
    let lemon = awning(1.75, [Coat::Cloth(Hue::Lemon), Coat::Cloth(Hue::White)]);
    let balcony = {
        let mut w = Icing::new();
        let wide = 2.05;
        w.block(WHITE, [wide, 0.13, 0.86], [0.0, -0.065, -0.42]);
        w.set(
            &balustrade(WHITE, wide - 0.02, 0.88, true),
            [0.0, 0.0, -0.73],
            id_quat(),
        );
        for e in [-1.0, 1.0] {
            w.block(
                WHITE,
                [0.08, 0.07, 0.68],
                [e * (wide / 2.0 - 0.11), 0.85, -0.36],
            );
            w.block(
                WHITE,
                [0.07, 0.80, 0.07],
                [e * (wide / 2.0 - 0.11), 0.42, -0.36],
            );
            // Brackets that curl like a wave.
            let mut hold = Icing::new();
            hold.strap(
                WHITE,
                &[[0.0, -0.75], [0.10, -0.42], [0.34, -0.22], [0.66, -0.17]],
                [0.12, 0.10],
                0.12,
                0.0,
            );
            w.set(&hold, [e * 0.68, 0.0, 0.0], quat_y(FRAC_PI_2));
        }
        w.set(
            &scallops(wide, 0.12, 9, [WHITE; 2]),
            [0.0, -0.09, -0.86],
            id_quat(),
        );
        w
    };
    let mut sides = Icing::new();
    let mut at = |what: &Icing, x: f32, y: f32, z: f32, yaw: f32| {
        sides.set(what, [x, y, z], quat_y(yaw));
    };
    let [front, back] = WALL;
    let mid = (front + back) / 2.0;
    for e in [-1.0, 1.0] {
        // To the sea: two bays between the rotunda and the turret.
        for x in [5.70, 7.74] {
            at(&salon, e * x, TERRACE + 0.58, front, 0.0);
            at(&shuttered, e * x, FIRST + 0.36, front, 0.0);
        }
        at(&lemon, e * 6.72, TERRACE + 3.28, front - 0.04, 0.0);
        // The ends.
        let yaw = -e * FRAC_PI_2;
        for z in [mid - 0.25, mid + 2.15] {
            at(&salon, e * HALF, TERRACE + 0.58, z, yaw);
            at(&shuttered, e * HALF, FIRST + 0.36, z, yaw);
        }
        at(&balcony, e * HALF, FIRST + 0.28, mid + 2.15, yaw);
        // The land side.
        for x in [3.0, 5.6, 8.2] {
            at(&shuttered, e * x, FIRST + 0.36, back, PI);
            if x > 5.5 {
                at(&balcony, e * x, FIRST + 0.28, back, PI);
            }
            if (e * x - 5.6).abs() > 0.1 {
                at(&salon, e * x, TERRACE + 0.58, back, PI);
            }
        }
    }
    at(
        &door([1.30, 2.10], Head::Round, TURQUOISE),
        5.6,
        TERRACE - 0.012,
        back,
        PI,
    );
    at(
        &awning(2.3, [Coat::Cloth(Hue::Aqua), Coat::Cloth(Hue::White)]),
        5.6,
        TERRACE + 3.30,
        back + 0.04,
        PI,
    );
    let mut parts = vec![sides.here()];
    for e in [-1.0, 1.0] {
        for x in [5.6, 8.2] {
            parts.push(firm(slab(
                [1.9, 0.10, 0.80],
                [e * x, FIRST + 0.215, back + 0.42],
                WHITE,
            )));
        }
    }
    parts
}

/// The rotunda: arcade, balcony, two floors of tall windows, dome.
fn rotunda() -> Vec<Generator> {
    let foot = |y: f32| [0.0, y, BOW];
    let mut parts = vec![firm(cut_round(
        &[
            (0.0, 0.0),
            (ROUND, 0.0),
            (ROUND, CROWN - TERRACE),
            (0.0, CROWN - TERRACE),
        ],
        56,
        foot(TERRACE - 0.01),
        PINK,
    ))];
    // The balcony's floor, on the arcade.
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (BALCONY - 0.24, 0.0),
            (BALCONY - 0.16, 0.10),
            (BALCONY - 0.02, 0.14),
            (BALCONY, 0.22),
            (BALCONY, 0.30),
            (0.0, 0.30),
        ],
        56,
        foot(FIRST - 0.30),
        WHITE,
    )));
    let half = PI / BAYS as f32;
    let chord = 2.0 * ARCADE * half.sin();
    let arch = Arch {
        long: chord,
        wide: chord - 0.48,
        spring: 2.02,
        top: 3.34,
        thick: 0.26,
        head: Head::Foils(5),
    };
    let mut span = Icing::new();
    span.set(
        &arch.draw(WHITE, TURQUOISE),
        [0.0, 0.0, -ARCADE * half.cos()],
        id_quat(),
    );
    // A pearl over every arch, bulbs along its head.
    span.set(
        &shell(0.30, 7, [Coat::Paint(Hue::Shell), WHITE], Coat::Gold),
        [0.0, 3.06, -ARCADE * half.cos() - 0.16],
        id_quat(),
    );
    let mut post = Icing::new();
    post.set(&column(WHITE, 0.13, 2.05), [0.0, 0.0, -ARCADE], id_quat());
    post.block(WHITE, [0.34, 1.32, 0.34], [0.0, 2.68, -ARCADE]);
    let mut arcade = Icing::new();
    for i in -3..=3 {
        arcade.set(&span, [0.0; 3], quat_y(bay(i)));
    }
    let mut pillars = Vec::new();
    for i in -4..=3 {
        let yaw = bay(i) + half;
        arcade.set(&post, [0.0; 3], quat_y(yaw));
        let at = turned(quat_y(yaw), [0.0, TERRACE + 1.0, -ARCADE]);
        pillars.push(firm(slab(
            [0.24, 2.0, 0.24],
            plus(at, [0.0, 0.0, BOW]),
            WHITE,
        )));
    }
    parts.push(arcade.part(foot(TERRACE), id_quat()));
    parts.extend(pillars);
    // Tongues under the balcony, balusters and globes on it.
    let mut hem = Icing::new();
    let mut tongue = Icing::new();
    let n = 7;
    let wide = 2.0 * BALCONY * (PI / (BAYS * n) as f32).tan() * 1.01;
    tongue.set(
        &scallops(wide, 0.24, 1, [WHITE; 2]),
        [0.0, FIRST - 0.13, -BALCONY + 0.02],
        id_quat(),
    );
    let mut few = Icing::new();
    for i in 0..n {
        let turn = quat_y(TAU * (i as f32 - 3.0) / (BAYS * n) as f32);
        few.set(&tongue, [0.0; 3], turn);
    }
    let r = BALCONY - 0.17;
    let side = 2.0 * r * half.sin();
    let fence = balustrade(WHITE, side - 0.20, 0.90, false);
    let mut stand = Icing::new();
    stand.block(WHITE, [0.26, 0.98, 0.26], [0.0, FIRST + 0.48, -r]);
    stand.block(WHITE, [0.34, 0.07, 0.34], [0.0, FIRST + 0.98, -r]);
    stand.set(&knob(Coat::Bulb, 0.115), [0.0, FIRST + 1.13, -r], id_quat());
    for i in -3..=3 {
        hem.set(&few, [0.0; 3], quat_y(bay(i)));
        hem.set(
            &fence,
            turned(quat_y(bay(i)), [0.0, FIRST, -r * half.cos()]),
            quat_y(bay(i)),
        );
    }
    for i in -4..=3 {
        hem.set(&stand, [0.0; 3], quat_y(bay(i) + half));
    }
    parts.push(hem.part(foot(0.0), id_quat()));
    // Its windows: doors to the terrace, tall ones under awnings, round
    // heads above, pilasters between.
    let near = -ROUND - 0.012;
    let mut wall = Icing::new();
    let salon = window([1.02, 1.96], Head::Round, 3, None);
    let french = window([0.98, 1.80], Head::Flat, 3, None);
    let upper = window([0.88, 1.12], Head::Foils(3), 2, None);
    let shade = Awning {
        wide: 1.44,
        out: 0.92,
        fall: 0.46,
        skirt: 0.18,
        stripes: 7,
        coats: [Coat::Cloth(Hue::Lemon), Coat::Cloth(Hue::White)],
    }
    .draw();
    for i in -3..=3 {
        let mut one = Icing::new();
        if i != 0 {
            one.set(&salon, [0.0, TERRACE + 0.42, near], id_quat());
        }
        one.set(&french, [0.0, FIRST + 0.10, near], id_quat());
        one.set(&shade, [0.0, FIRST + 2.62, near + 0.01], id_quat());
        one.set(&upper, [0.0, SECOND + 0.72, near], id_quat());
        one.set(
            &shell(0.25, 7, [CORAL, WHITE], WHITE),
            [0.0, SECOND + 0.24, near - 0.012],
            id_quat(),
        );
        wall.set(&one, [0.0; 3], quat_y(bay(i)));
    }
    let mut pilaster = Icing::new();
    let high = CROWN - FIRST - 0.35;
    pilaster.block(WHITE, [0.26, high, 0.12], [0.0, FIRST + high / 2.0, near]);
    pilaster.block(WHITE, [0.38, 0.16, 0.20], [0.0, CROWN - 0.50, near]);
    for i in -4..=3 {
        wall.set(&pilaster, [0.0; 3], quat_y(bay(i) + half));
    }
    parts.push(wall.part(foot(0.0), id_quat()));
    parts.push(
        door([1.70, 2.20], Head::Round, TURQUOISE)
            .part([0.0, TERRACE, BOW - ROUND - 0.02], id_quat()),
    );
    parts.push(ring(foot(SECOND - 0.12), ROUND, [0.13, 0.26], 56));
    parts.extend(crown());
    parts
}

/// The rotunda's cornice, its drum and its dome.
fn crown() -> Vec<Generator> {
    let foot = |y: f32| [0.0, y, BOW];
    let out = 0.62;
    let mut parts = vec![
        ring(foot(CROWN - 0.16), ROUND, [out, 0.52], 56),
        fringe(foot(CROWN + 0.08), ROUND + 0.52, 0.34, 56, [WHITE; 2]),
    ];
    let top = CROWN + 0.36;
    // The parapet: balusters between urns.
    let mut parapet = Icing::new();
    let r = ROUND + 0.28;
    let half = PI / BAYS as f32;
    let side = 2.0 * r * half.sin();
    let one = balustrade(WHITE, side - 0.22, 0.74, false);
    let vase = urn(0.66, Some(Coat::Bloom));
    let mut bay_of = Icing::new();
    bay_of.set(&one, [0.0, 0.0, -r * half.cos()], id_quat());
    let mut bulbs = Icing::new();
    bulbs.set(
        &knob(Coat::Bulb, 0.062),
        [0.0, -0.22, -ROUND - out - 0.02],
        id_quat(),
    );
    for i in 0..3 {
        let turn = quat_y(TAU * (i as f32 - 1.0) / (3 * BAYS) as f32);
        bay_of.set(&bulbs, [0.0; 3], turn);
    }
    parapet.round(&bay_of, BAYS, 0.0);
    let mut post = Icing::new();
    post.block(WHITE, [0.26, 0.80, 0.26], [0.0, 0.40, -r]);
    post.set(&vase, [0.0, 0.80, -r], id_quat());
    parapet.round(&post, BAYS, half);
    parts.push(parapet.part(foot(top), id_quat()));
    // The drum, pierced by lit eyes.
    let [dr, dh] = [3.35, 1.42];
    parts.push(firm(cut_round(
        &[(0.0, 0.0), (dr, 0.0), (dr, dh), (0.0, dh)],
        48,
        foot(top - 0.03),
        CREAM,
    )));
    let mut eye = Icing::new();
    let circle = crate::catalogue::items::steampunk::wrought::arc([0.0; 2], 0.34, [0.0, TAU], 13);
    eye.sheet(Coat::Room, &circle[..12], -0.02);
    eye.strap(
        WHITE,
        &crate::catalogue::items::steampunk::wrought::arc([0.0; 2], 0.38, [0.0, TAU], 13),
        [0.11; 2],
        0.14,
        0.0,
    );
    eye.bar(WHITE, [-0.33, 0.0, -0.03], [0.33, 0.0, -0.03], 0.035);
    eye.bar(WHITE, [0.0, -0.33, -0.032], [0.0, 0.33, -0.032], 0.035);
    let mut set = Icing::new();
    set.set(&eye, [0.0, 0.72, -dr - 0.015], id_quat());
    let mut rib = Icing::new();
    rib.block(
        TURQUOISE,
        [0.24, dh - 0.30, 0.10],
        [0.0, dh / 2.0 - 0.02, -dr],
    );
    let mut eyes = Icing::new();
    eyes.round(&set, 12, 0.0);
    eyes.round(&rib, 12, PI / 12.0);
    parts.push(eyes.part(foot(top), id_quat()));
    let eaves = top + dh - 0.10;
    parts.push(ring(foot(eaves), dr, [0.30, 0.34], 48));
    parts.push(fringe(foot(eaves + 0.14), dr + 0.26, 0.24, 48, [WHITE; 2]));
    // The great dome, its ribs strung with bulbs.
    let shell_r = 3.32;
    let shell_h = 4.30;
    let dome_foot = foot(eaves + 0.31);
    let mut all = dome(
        dome_foot,
        [shell_r, shell_h],
        Swell::Onion,
        56,
        12,
        Hue::Turquoise,
    );
    // Its spike makes way for a lantern.
    all.pop();
    parts.extend(all);
    let mut string = Icing::new();
    for (x, y) in [
        (1.075, 0.10),
        (1.10, 0.20),
        (1.06, 0.31),
        (0.98, 0.42),
        (0.85, 0.51),
        (0.69, 0.60),
        (0.53, 0.67),
        (0.38, 0.74),
    ] {
        string.set(
            &knob(Coat::Bulb, 0.055),
            [x * shell_r + 0.10, y * shell_h + 0.03, 0.0],
            id_quat(),
        );
    }
    let mut strings = Icing::new();
    strings.round(&string, 12, PI / 12.0);
    parts.push(strings.part(dome_foot, id_quat()));
    let head = eaves + 0.31 + shell_h * 0.815;
    parts.push(ring(foot(head), 0.62, [0.26, 0.22], 24));
    parts.extend(
        Kiosk {
            r: 0.62,
            column: 0.050,
            sides: 8,
            spring: 0.72,
            top: 1.14,
            foils: 3,
            dome: [0.70, 1.05],
            swell: Swell::Onion,
            ribs: 8,
            wall: WHITE,
            bead: TURQUOISE,
            tiles: Hue::Turquoise,
        }
        .build(foot(head + 0.21), false),
    );
    parts.push(knob(Coat::Globe, 0.26).part(foot(head + 0.62), id_quat()));
    parts
}

/// The turrets at the front's ends, the stair tower at the back.
fn turrets() -> Vec<Generator> {
    let mut parts = Vec::new();
    let z = WALL[0] + 0.25;
    let salon = window([0.86, 1.86], Head::Round, 3, None);
    let upper = window([0.80, 1.36], Head::Round, 2, None);
    let mut faces = Icing::new();
    for i in -2..=2 {
        let mut one = Icing::new();
        let near = -TURRET - 0.012;
        one.set(&salon, [0.0, TERRACE + 0.62, near], id_quat());
        one.set(&upper, [0.0, FIRST + 0.62, near], id_quat());
        one.set(
            &shell(0.24, 7, [CORAL, WHITE], WHITE),
            [0.0, FIRST - 0.52, near - 0.02],
            id_quat(),
        );
        faces.set(&one, [0.0; 3], quat_y(TAU * i as f32 / 8.0));
    }
    for e in [-1.0, 1.0] {
        let at = |y: f32| [e * HALF, y, z];
        parts.push(firm(cut_round(
            &[
                (0.0, 0.0),
                (TURRET + 0.10, 0.0),
                (TURRET + 0.10, 0.52),
                (TURRET, 0.60),
                (TURRET, SECOND - TERRACE + 0.40),
                (0.0, SECOND - TERRACE + 0.40),
            ],
            28,
            at(TERRACE - 0.012),
            PINK,
        )));
        parts.push(faces.part(at(0.0), quat_y(-e * TAU / 16.0)));
        parts.push(ring(at(FIRST - 0.12), TURRET, [0.12, 0.24], 28));
        parts.push(ring(at(SECOND + 0.02), TURRET, [0.42, 0.42], 28));
        parts.push(fringe(
            at(SECOND + 0.22),
            TURRET + 0.35,
            0.28,
            28,
            [WHITE; 2],
        ));
        // A gallery, and the lantern room behind it.
        let top = SECOND + 0.43;
        let r = TURRET + 0.18;
        let mut gallery = Icing::new();
        let sides = 8;
        let side = 2.0 * r * (PI / sides as f32).sin();
        let mut one = Icing::new();
        one.set(
            &balustrade(WHITE, side - 0.16, 0.70, false),
            [0.0, 0.0, -r * (PI / sides as f32).cos()],
            id_quat(),
        );
        let mut post = Icing::new();
        post.block(WHITE, [0.19, 0.78, 0.19], [0.0, 0.38, -r]);
        post.set(&knob(WHITE, 0.11), [0.0, 0.87, -r], id_quat());
        gallery.round(&one, sides, 0.0);
        gallery.round(&post, sides, PI / sides as f32);
        parts.push(gallery.part(at(top), id_quat()));
        parts.extend(lantern_room(
            at(top - 0.02),
            [1.36, 2.35],
            8,
            Coat::Stucco(Hue::White),
            2.45,
            Hue::Turquoise,
        ));
    }
    // The stairs climb behind three tall windows, one over the other.
    let r = 1.75;
    let at = |y: f32| [0.0, y, WALL[1] + 0.10];
    let high = 9.10;
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (r, 0.0),
            (r, high - TERRACE),
            (0.0, high - TERRACE),
        ],
        28,
        at(TERRACE - 0.014),
        PINK,
    )));
    let slim = window([0.62, 1.70], Head::Round, 3, None);
    let mut climb = Icing::new();
    for i in 3..=5 {
        let turn = quat_y(TAU * i as f32 / 8.0);
        for k in 0..3 {
            let y = TERRACE + 0.75 + 2.70 * k as f32 + 0.62 * (i as f32 - 4.0);
            climb.set(&slim, turned(turn, [0.0, y, -r - 0.012]), turn);
        }
    }
    parts.push(climb.part(at(0.0), id_quat()));
    parts.push(ring(at(high - 0.06), r, [0.36, 0.38], 28));
    parts.push(fringe(at(high + 0.13), r + 0.30, 0.26, 28, [WHITE; 2]));
    parts.extend(dome(
        at(high + 0.31),
        [r * 0.98, 2.30],
        Swell::Onion,
        28,
        8,
        Hue::Turquoise,
    ));
    parts
}

/// What stands on the terrace and before it.
fn grounds() -> Vec<Generator> {
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.extend(lamp_post(
            [e * 2.75, TERRACE - 0.01, BOW - APRON + 0.75],
            3.30,
            0.0,
            Some(3.3),
        ));
        parts.extend(tub(
            [e * 1.75, TERRACE - 0.01, BOW - ROUND - 0.62],
            0.32,
            CORAL,
            [0.48, 1.05],
        ));
        // Tables under parasols before the wings.
        for (x, hue) in [(7.15, Hue::Rose), (9.05, Hue::Lemon)] {
            let at = [e * x, TERRACE - 0.004, -1.72 - 0.25 * (x - 8.0).abs()];
            parts.push(firm(cut_round(
                &[
                    (0.0, 0.0),
                    (0.22, 0.0),
                    (0.035, 0.07),
                    (0.030, 0.67),
                    (0.44, 0.735),
                    (0.0, 0.75),
                ],
                18,
                at,
                WHITE,
            )));
            parts.push(limb(
                &[
                    [at[0], at[1] + 0.7, at[2], 0.024],
                    [at[0], at[1] + 2.38, at[2], 0.022],
                ],
                [8, 2],
                WHITE,
            ));
            parts.push(
                canopy(
                    0.98,
                    0.40,
                    12,
                    0.16,
                    [Coat::Cloth(hue), Coat::Cloth(Hue::White)],
                )
                .part(plus(at, [0.0, 2.0, 0.0]), id_quat()),
            );
            let mut chairs = Icing::new();
            let mut chair = Icing::new();
            chair.block(Coat::Cloth(hue), [0.40, 0.07, 0.38], [0.0, 0.45, -0.72]);
            for (dx, dz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                chair.block(
                    WHITE,
                    [0.036, 0.44, 0.036],
                    [0.17 * dx, 0.22, -0.72 + 0.16 * dz],
                );
            }
            chair.block_turned(
                WHITE,
                [0.40, 0.44, 0.035],
                [0.0, 0.70, -0.93],
                quat_x(-0.16),
            );
            for turn in [0.9, 2.6, 4.6] {
                chairs.set(&chair, [0.0; 3], quat_y(turn));
            }
            parts.push(chairs.part(at, id_quat()));
            if hue == Hue::Rose {
                parts.extend(lemonade(plus(at, [0.15, 0.75, -0.12])));
            }
        }
        parts.extend(palm([e * 8.55, -0.15, -5.55], 7.6, 2.35, [e * 0.75, -0.40]));
        parts.push(
            flag(
                1.5,
                0.95,
                [[CORAL, WHITE], [TURQUOISE, LEMON]][(e > 0.0) as usize],
            )
            .part([e * 3.9, 13.0, 3.2], quat_y(0.35)),
        );
        parts.push(limb(
            &[[e * 3.9, 10.2, 3.2, 0.050], [e * 3.9, 13.1, 3.2, 0.032]],
            [8, 2],
            WHITE,
        ));
    }
    // The lamp over the doors.
    let lamp = [0.0, TERRACE + 2.86, BOW - ROUND - 0.62];
    let mut chain = Icing::new();
    chain.bar(
        Coat::Gold,
        plus(lamp, [0.0, 0.15, 0.0]),
        plus(lamp, [0.0, 0.46, 0.0]),
        0.03,
    );
    chain.stump(
        Coat::Gold,
        [0.30, 0.09, 0.30],
        plus(lamp, [0.0, 0.19, 0.0]),
        id_quat(),
        0.5,
    );
    parts.push(chain.here());
    parts.push(lit(
        boss([0.19; 3], [10, 16], lamp, Coat::Globe),
        Lamp::Bulb { over: 2.85 },
    ));
    parts
}

fn build_tree() -> Generator {
    let mut parts = terrace();
    parts.extend(wings());
    parts.extend(openings());
    parts.extend(rotunda());
    parts.extend(turrets());
    parts.extend(grounds());
    let root = parts.remove(0);
    let mut root = nest(root, bound_firm(parts));
    root.audio = super::fx::sea_breeze();
    root
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The grand hotel is the kit's lit hero: escalation's pass over a
    /// broken town needs lights to put out.
    #[test]
    fn the_hotel_keeps_its_glow() {
        let built = GrandHotel.build("");
        assert!(crate::catalogue::items::util::has_emissive(&built));
    }
}
