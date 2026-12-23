//! Boardwalk shops - a resort secondary (#972): three round kiosks on a deck
//! by the water, each under the roof of its trade. Ices are sold beneath a
//! scoop of strawberry with a cherry on it, shells and windmills beneath a
//! turquoise dome, lemonade beneath half a lemon. Striped skirts hang round
//! all three, bulbs and pennants run from roof to roof.

use std::f32::consts::{PI, TAU};

use crate::catalogue::items::util::{
    boss, cut_round, firm, footing, id_quat, limb, nest, plus, quat_mul, quat_x, quat_y, quat_z,
    slab, thrown, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::RESORT_BAND;
use super::beach::{
    ball, bench, bulb, canopy, lamp_post, lemonade, pail, pennants, pinwheel, skirt, strung, tub,
};
use super::coats::{CORAL, Coat, Hue, LEMON, TURQUOISE, WHITE};
use super::domes::{Swell, dome, finial, ring};
use super::figures::gull;
use super::icing::{
    Arch, Head, Icing, bound, column, door, knob, scallops, shell, starfish, waves,
};

pub struct BoardwalkShops;

impl CatalogueEntry for BoardwalkShops {
    fn slug(&self) -> &'static str {
        "boardwalk_shops"
    }
    fn name(&self) -> &'static str {
        "Boardwalk Shops"
    }
    fn description(&self) -> &'static str {
        "Three round kiosks on a deck: ices under a strawberry scoop, shells, and lemonade."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CoastalResort]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        RESORT_BAND
    }
    fn leads(&self) -> bool {
        true
    }
    fn site(&self) -> SitePreference {
        SitePreference::Shore
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 34.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const CLEARANCE: f32 = 8.0;
const DECK: f32 = 0.40;
/// The deck's half width, its front and its back.
const HALF: f32 = 6.7;
const EDGE: [f32; 2] = [-3.45, 2.75];
/// How far the kiosks stand from the middle, and how far back.
const APART: f32 = 4.35;
const BACK: f32 = 0.55;
/// The height of a counter.
const COUNTER: f32 = 1.02;

/// A kiosk of the row.
struct Stall {
    x: f32,
    r: f32,
    /// From the counter to where its arches spring, and to its cornice.
    spring: f32,
    top: f32,
    skin: Hue,
    cloth: Hue,
}

const ICES: Stall = Stall {
    x: -APART,
    r: 1.42,
    spring: 0.86,
    top: 1.62,
    skin: Hue::Shell,
    cloth: Hue::Rose,
};
const SHELLS: Stall = Stall {
    x: 0.0,
    r: 1.62,
    spring: 1.10,
    top: 1.98,
    skin: Hue::Aqua,
    cloth: Hue::Turquoise,
};
const LEMONS: Stall = Stall {
    x: APART,
    r: 1.42,
    spring: 0.86,
    top: 1.62,
    skin: Hue::Pistachio,
    cloth: Hue::Lemon,
};

impl Stall {
    /// A point of its counter: `out` a share of its radius, at the turn from
    /// its front.
    fn on(&self, turn: f32, out: f32) -> [f32; 3] {
        let at = turned(quat_y(turn), [0.0, 0.0, -self.r * out]);
        plus(at, [self.x, DECK + COUNTER + 0.05, BACK])
    }

    fn eaves(&self) -> f32 {
        DECK + COUNTER + self.top
    }

    /// Counter, columns, arches, skirt: all but its roof and its goods.
    fn build(&self) -> Vec<Generator> {
        const SIDES: usize = 8;
        let foot = [self.x, DECK, BACK];
        let r = self.r;
        let mut parts = vec![
            firm(cut_round(
                &[(0.0, -0.02), (r, -0.02), (r, COUNTER), (0.0, COUNTER)],
                32,
                foot,
                Coat::Upright(self.skin, 0.12),
            )),
            // A foot, and the counter's edge.
            ring(foot, r, [0.07, 0.20], 32),
            cut_round(
                &[
                    (0.0, 0.0),
                    (r + 0.10, 0.0),
                    (r + 0.17, 0.035),
                    (r + 0.17, 0.075),
                    (0.0, 0.075),
                ],
                32,
                plus(foot, [0.0, COUNTER - 0.025, 0.0]),
                WHITE,
            ),
        ];
        let half = PI / SIDES as f32;
        let round = r - 0.09;
        let side = 2.0 * round * half.sin();
        let arch = Arch {
            long: side,
            wide: side - 0.19,
            spring: self.spring,
            top: self.top,
            thick: 0.10,
            head: Head::Foils(3),
        };
        let mut one = Icing::new();
        one.set(
            &arch.draw(Coat::Paint(self.skin), WHITE),
            [0.0, 0.0, -round * half.cos()],
            id_quat(),
        );
        let mut frame = Icing::new();
        frame.round(&one, SIDES, 0.0);
        let mut post = Icing::new();
        post.set(
            &column(WHITE, 0.045, self.spring + 0.02),
            [0.0, 0.0, -round],
            id_quat(),
        );
        let up = self.top - self.spring;
        post.block(
            WHITE,
            [0.11, up, 0.11],
            [0.0, self.spring + up / 2.0, -round],
        );
        frame.round(&post, SIDES, half);
        parts.push(frame.part(plus(foot, [0.0, COUNTER + 0.04, 0.0]), id_quat()));
        // The core that carries its shelves, painted like its counter.
        parts.push(firm(cut_round(
            &[
                (0.0, 0.0),
                (0.42, 0.0),
                (0.42, self.top + 0.02),
                (0.0, self.top + 0.02),
            ],
            12,
            plus(foot, [0.0, COUNTER, 0.0]),
            Coat::Paint(self.skin),
        )));
        // Counter panels: a shell in every other one, scallops all round.
        let mut face = Icing::new();
        let near = -r - 0.004;
        face.set(
            &shell(0.21, 7, [Coat::Paint(self.cloth), WHITE], WHITE),
            [0.0, 0.42, near],
            id_quat(),
        );
        let mut faces = Icing::new();
        for i in 0..8 {
            if i != 4 {
                faces.set(&face, [0.0; 3], quat_y(TAU * i as f32 / 8.0));
            }
        }
        parts.push(faces.part(foot, id_quat()));
        parts.push(super::domes::fringe(
            plus(foot, [0.0, COUNTER - 0.02, 0.0]),
            r + 0.115,
            0.12,
            40,
            [WHITE, Coat::Paint(self.cloth)],
        ));
        // The keeper's door, to the land.
        parts.push(
            door([0.74, COUNTER - 0.12], Head::Flat, Coat::Paint(self.cloth))
                .part(plus(foot, [0.0, 0.0, r - 0.02]), quat_y(PI)),
        );
        // The striped skirt under the cornice.
        let eaves = [self.x, self.eaves(), BACK];
        parts.push(
            skirt(
                [r - 0.06, r + 0.78],
                0.36,
                24,
                0.20,
                [Coat::Cloth(self.cloth), Coat::Cloth(Hue::White)],
            )
            .part(plus(eaves, [0.0, 0.09, 0.0]), id_quat()),
        );
        parts.push(ring(
            plus(eaves, [0.0, 0.04, 0.0]),
            r - 0.06,
            [0.17, 0.20],
            32,
        ));
        let one = bulb(0.046);
        let mut hung = Icing::new();
        // Each at a seam of the skirt, in the notch between two tongues.
        hung.set(&one, [0.0, -0.33, -1.0086 * (r + 0.78) + 0.01], id_quat());
        let mut bulbs = Icing::new();
        bulbs.round(&hung, 12, 0.13);
        parts.push(bulbs.part(eaves, id_quat()));
        parts
    }
}

/// The deck, its steps and its edge of waves.
fn deck() -> Vec<Generator> {
    let [z0, z1] = EDGE;
    let [deep, mid] = [z1 - z0, (z0 + z1) / 2.0];
    let mut parts = vec![firm(slab(
        [2.0 * HALF, 0.30, deep],
        [0.0, DECK - 0.15, mid],
        Coat::Upright(Hue::Deck, 0.15),
    ))];
    parts.push(footing(2.0 * HALF - 0.6, deep - 0.6, [0.0, mid], CLEARANCE));
    let mut edge = Icing::new();
    let front = waves(WHITE, 2.0 * HALF, 0.19, 40);
    for (z, yaw) in [(z0, 0.0), (z1, PI)] {
        let turn = quat_y(yaw);
        edge.set(
            &front,
            plus([0.0, DECK - 0.15, z], turned(turn, [0.0, 0.0, -0.030])),
            turn,
        );
        edge.block(
            TURQUOISE,
            [2.0 * HALF + 0.03, 0.26, 0.05],
            [0.0, DECK - 0.15, z],
        );
    }
    let end = waves(WHITE, deep, 0.19, 18);
    for e in [-1.0, 1.0] {
        let turn = quat_y(-e * PI / 2.0);
        edge.set(
            &end,
            plus(
                [e * HALF, DECK - 0.15, mid],
                turned(turn, [0.0, 0.0, -0.030]),
            ),
            turn,
        );
        edge.block(TURQUOISE, [0.05, 0.26, deep], [e * HALF, DECK - 0.15, mid]);
    }
    parts.push(edge.here());
    // One broad step before the kiosks, one behind.
    for (z, e) in [(z0, -1.0), (z1, 1.0)] {
        parts.push(firm(slab(
            [7.4, 0.45, 0.42],
            [0.0, DECK / 2.0 - 0.225, z + e * 0.21],
            Coat::Stucco(Hue::White),
        )));
        parts.push(slab(
            [7.48, 0.045, 0.46],
            [0.0, DECK / 2.0 - 0.012, z + e * 0.23],
            Coat::Paint(Hue::Deck),
        ));
    }
    parts
}

/// The three roofs.
fn roofs() -> Vec<Generator> {
    let mut parts = Vec::new();
    // A scoop of strawberry that has begun to run, a wafer, a cherry.
    let at = [ICES.x, ICES.eaves() + 0.20, BACK];
    let r = ICES.r;
    let berry = Coat::Paint(Hue::Shell);
    parts.push(firm(thrown(
        &[
            (0.0, -0.05),
            (r * 0.90, -0.05),
            (r * 1.02, 0.06),
            (r * 1.00, 0.20),
            (r * 0.93, 0.27),
            (r * 0.95, 0.42),
            (r * 0.88, 0.72),
            (r * 0.68, 1.04),
            (r * 0.38, 1.26),
            (0.0, 1.33),
        ],
        32,
        at,
        berry,
    )));
    let mut run = Icing::new();
    for i in 0..18 {
        let turn = TAU * i as f32 / 18.0;
        let long = 0.16 + 0.11 * ((i * 7) % 5) as f32 / 4.0;
        run.stump(
            Coat::Paint(Hue::White),
            [0.20, long, 0.10],
            turned(quat_y(turn), [0.0, 0.92 - long / 2.0, -r * 0.795]),
            quat_mul(quat_y(turn), quat_x(-0.62)),
            0.0,
        );
        run.set(
            &knob(Coat::Paint(Hue::White), 0.085),
            turned(quat_y(turn), [0.0, 0.88 - long, -r * 0.80 - 0.33 * long]),
            quat_y(turn),
        );
    }
    parts.push(run.part(at, id_quat()));
    // Cream over it, down to where it runs.
    parts.push(thrown(
        &[
            (r * 0.80, 0.80),
            (r * 0.86, 0.84),
            (r * 0.72, 1.06),
            (r * 0.40, 1.30),
            (0.0, 1.38),
        ],
        32,
        at,
        WHITE,
    ));
    // Sprinkles.
    let mut sugar = Icing::new();
    for i in 0..22 {
        let turn = 2.399 * i as f32;
        let t = 0.18 + 0.60 * ((i * 5) % 22) as f32 / 22.0;
        let up = 1.385 - 0.52 * t * t - 0.06 * t;
        let hue = [Hue::Turquoise, Hue::Lemon, Hue::Coral, Hue::Pistachio][i % 4];
        sugar.block_turned(
            Coat::Paint(hue),
            [0.13, 0.045, 0.045],
            turned(quat_y(turn), [0.0, up, -r * t]),
            quat_mul(
                quat_y(turn),
                quat_mul(quat_x(-0.6 * t), quat_y(1.1 * i as f32)),
            ),
        );
    }
    let mut wafer = Icing::new();
    for i in 0..2 {
        let turn = quat_mul(
            quat_y(0.5 + 0.35 * i as f32),
            quat_z(-0.42 + 0.10 * i as f32),
        );
        let mut one = Icing::new();
        one.block(Coat::Straw, [0.30, 1.05, 0.055], [0.0, 0.52, 0.0]);
        for k in 0..3 {
            let y = 0.62 + 0.16 * k as f32;
            one.block(Coat::Paint(Hue::Teak), [0.31, 0.022, 0.065], [0.0, y, 0.0]);
        }
        wafer.set(&one, [0.42, 0.92, -0.10 + 0.22 * i as f32], turn);
    }
    sugar.set(&wafer, [0.0; 3], id_quat());
    parts.push(sugar.part(at, id_quat()));
    parts.push(boss(
        [0.20, 0.19, 0.20],
        [10, 18],
        plus(at, [0.0, 1.53, 0.0]),
        CORAL,
    ));
    parts.push(limb(
        &[
            [at[0], at[1] + 1.68, at[2], 0.016],
            [at[0] + 0.05, at[1] + 1.90, at[2], 0.014],
            [at[0] + 0.17, at[1] + 2.05, at[2], 0.018],
        ],
        [6, 2],
        Coat::Leaf,
    ));
    // The turquoise dome over the shells, on a drum of little windows.
    let at = [SHELLS.x, SHELLS.eaves() + 0.20, BACK];
    let r = SHELLS.r;
    parts.push(cut_round(
        &[(0.0, 0.0), (r * 0.92, 0.0), (r * 0.66, 0.24), (0.0, 0.24)],
        32,
        at,
        Coat::Scales(Hue::Turquoise),
    ));
    parts.push(cut_round(
        &[(0.0, 0.0), (r * 0.60, 0.0), (r * 0.60, 0.50), (0.0, 0.50)],
        24,
        plus(at, [0.0, 0.20, 0.0]),
        Coat::Paint(Hue::White),
    ));
    let mut lights = Icing::new();
    let mut pane = Icing::new();
    let mut line = super::icing::head_line(Head::Round, 0.24, 0.20, 0.0);
    line.push([-0.12, 0.0]);
    line.push([0.12, 0.0]);
    pane.sheet(Coat::Room, &line, 0.0);
    let mut hood = super::icing::head_line(Head::Round, 0.24, 0.20, 0.018);
    hood.insert(0, [0.138, 0.0]);
    hood.push([-0.138, 0.0]);
    pane.strap(TURQUOISE, &hood, [0.036; 2], 0.05, 0.0);
    let mut one = Icing::new();
    one.set(&pane, [0.0, 0.28, -r * 0.60 - 0.010], id_quat());
    lights.round(&one, 10, 0.0);
    parts.push(lights.part(at, id_quat()));
    parts.push(ring(plus(at, [0.0, 0.66, 0.0]), r * 0.60, [0.14, 0.15], 28));
    parts.extend(dome(
        plus(at, [0.0, 0.79, 0.0]),
        [r * 0.66, 1.45],
        Swell::Onion,
        28,
        10,
        Hue::Turquoise,
    ));
    // Half a lemon, its leaf still on.
    let at = [LEMONS.x, LEMONS.eaves() + 0.20, BACK];
    let r = LEMONS.r;
    parts.push(firm(thrown(
        &[
            (0.0, -0.03),
            (r * 0.98, -0.03),
            (r * 1.04, 0.10),
            (r * 1.02, 0.34),
            (r * 0.86, 0.72),
            (r * 0.58, 1.05),
            (r * 0.30, 1.27),
            (r * 0.17, 1.42),
            (r * 0.15, 1.54),
            (0.0, 1.62),
        ],
        32,
        at,
        LEMON,
    )));
    // The segments of the other half are its rim.
    let mut cut = Icing::new();
    let mut one = Icing::new();
    one.petal(WHITE, &[[r * 0.99, 0.135, 0.045], [r * 1.055, 0.02, 0.060]]);
    cut.round(&one, 16, 0.0);
    let leaf = |long: f32| {
        let mut w = Icing::new();
        w.petal(
            Coat::LightLeaf,
            &[
                [0.0, 0.0, 0.02],
                [0.30 * long, 0.14 * long, 0.16 * long],
                [0.65 * long, 0.13 * long, 0.17 * long],
                [long, -0.05 * long, 0.004],
            ],
        );
        w
    };
    cut.set(&leaf(0.95), [0.05, 1.56, 0.0], quat_y(0.6));
    cut.set(&leaf(0.75), [-0.04, 1.57, 0.0], quat_y(3.0));
    cut.bar(Coat::Leaf, [0.0, 1.55, 0.0], [0.05, 1.86, 0.02], 0.055);
    parts.push(cut.part(at, id_quat()));
    parts
}

/// What is sold.
fn goods() -> Vec<Generator> {
    let mut parts = Vec::new();
    // Ices: tubs of every colour, cones in a stand.
    let hues = [
        Hue::Shell,
        Hue::Cream,
        Hue::Pistachio,
        Hue::White,
        Hue::Lemon,
        Hue::Aqua,
        Hue::Peach,
    ];
    let mut ices = Icing::new();
    let mut cone = Icing::new();
    cone.stump(
        Coat::Straw,
        [0.085, 0.17, 0.085],
        [0.0, 0.085, 0.0],
        quat_x(PI),
        0.85,
    );
    for i in 0..7 {
        let turn = 0.36 * (i as f32 - 3.0);
        let at = ICES.on(turn, 0.74);
        ices.block_turned(
            WHITE,
            [0.25, 0.10, 0.25],
            plus(at, [0.0, 0.05, 0.0]),
            quat_y(turn),
        );
        ices.set(
            &knob(Coat::Paint(hues[i]), 0.125),
            plus(at, [0.0, 0.13, 0.0]),
            quat_y(turn),
        );
        let front = ICES.on(turn, 0.97);
        if i % 2 == 0 {
            ices.set(&cone, front, id_quat());
            let scoop = Coat::Paint(hues[(i + 3) % 7]);
            ices.set(
                &knob(scoop, 0.062),
                plus(front, [0.0, 0.205, 0.0]),
                quat_y(turn),
            );
        }
    }
    parts.push(ices.here());
    // The cone that stands out on the deck.
    let at = [ICES.x + 1.85, DECK, -1.95];
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (0.24, 0.0),
            (0.24, 0.10),
            (0.09, 0.16),
            (0.09, 0.20),
            (0.0, 0.20),
        ],
        18,
        at,
        TURQUOISE,
    )));
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (0.05, 0.0),
            (0.34, 1.05),
            (0.38, 1.08),
            (0.38, 1.20),
            (0.0, 1.20),
        ],
        18,
        plus(at, [0.0, 0.17, 0.0]),
        Coat::Straw,
    )));
    let mut ribs = Icing::new();
    for turn in 0..9 {
        for lean in [-0.9_f32, 0.9] {
            let a = TAU * turn as f32 / 9.0;
            let on = |t: f32| {
                let r = 0.05 + 0.29 * t + 0.008;
                let a = a + lean * t;
                [r * a.cos(), 1.05 * t, r * a.sin()]
            };
            ribs.bar(Coat::Paint(Hue::Teak), on(0.12), on(0.56), 0.016);
            ribs.bar(Coat::Paint(Hue::Teak), on(0.56), on(0.98), 0.018);
        }
    }
    parts.push(ribs.part(plus(at, [0.0, 0.17, 0.0]), id_quat()));
    for (x, y, z, r, coat) in [
        (-0.17, 1.52, 0.02, 0.27, Coat::Paint(Hue::Shell)),
        (0.18, 1.54, -0.04, 0.26, Coat::Paint(Hue::Pistachio)),
        (0.0, 1.86, 0.0, 0.27, Coat::Paint(Hue::Cream)),
    ] {
        parts.push(boss([r, 0.88 * r, r], [10, 18], plus(at, [x, y, z]), coat));
    }
    // Shells, stars, windmills, pails.
    let mut sea = Icing::new();
    for i in 0..5 {
        let turn = 0.40 * (i as f32 - 2.0);
        let coats = [Coat::Paint(hues[i]), WHITE];
        sea.set(
            &shell(0.17, 7, coats, WHITE),
            SHELLS.on(turn, 0.92),
            quat_mul(quat_y(turn), quat_x(0.35)),
        );
        let star = [CORAL, LEMON][i % 2];
        sea.set(
            &starfish(0.10, Coat::Paint([Hue::Coral, Hue::Lemon][i % 2])),
            plus(SHELLS.on(turn + 0.2, 0.74), [0.0, 0.10, 0.0]),
            quat_mul(quat_y(turn), quat_x(0.25)),
        );
        sea.set(
            &pinwheel(0.52, [star, WHITE]),
            SHELLS.on(turn, 0.60),
            quat_y(turn),
        );
    }
    parts.push(sea.here());
    for (i, hue) in [Hue::Coral, Hue::Lemon, Hue::Sky].into_iter().enumerate() {
        let at = [
            SHELLS.x - 1.35 + 0.33 * i as f32,
            DECK,
            -1.62 - 0.10 * (i % 2) as f32,
        ];
        parts.extend(pail(at, 0.12, Coat::Paint(hue)));
    }
    parts.push(ball(0.21).part([SHELLS.x + 1.45, DECK + 0.21, -1.55], quat_x(0.5)));
    parts.push(ball(0.16).part([SHELLS.x + 1.84, DECK + 0.16, -1.36], quat_x(1.9)));
    // Lemons in a heap, a jar of what becomes of them, glasses.
    let mut heap = Icing::new();
    let fruit = knob(LEMON, 0.062);
    let set = LEMONS.on(-0.55, 0.84);
    for (y, n, r) in [(0.05, 6, 0.13), (0.14, 3, 0.070), (0.22, 1, 0.0)] {
        for i in 0..n {
            let a = TAU * i as f32 / n as f32 + y;
            heap.set(&fruit, plus(set, [r * a.cos(), y, r * a.sin()]), quat_y(a));
        }
    }
    parts.push(heap.here());
    let jar = LEMONS.on(0.0, 0.80);
    parts.push(thrown(
        &[
            (0.0, 0.0),
            (0.15, 0.0),
            (0.17, 0.06),
            (0.17, 0.34),
            (0.12, 0.40),
            (0.0, 0.40),
        ],
        18,
        jar,
        Coat::Paint(Hue::Lemon),
    ));
    parts.push(ring(plus(jar, [0.0, 0.38, 0.0]), 0.10, [0.05, 0.06], 16));
    parts.push(boss(
        [0.045; 3],
        [6, 10],
        plus(jar, [0.0, 0.48, 0.0]),
        Coat::Gold,
    ));
    for turn in [0.42, 0.62, 0.84] {
        parts.extend(lemonade(LEMONS.on(turn, 0.90)));
    }
    parts
}

/// Tables under parasols, benches, lamps, and what is strung over them all.
fn promenade() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (e, hue) in [(-1.0, Hue::Lemon), (1.0, Hue::Rose)] {
        let at = [e * 2.55, DECK, -2.05];
        if e > 0.0 {
            parts.push(firm(cut_round(
                &[
                    (0.0, 0.0),
                    (0.22, 0.0),
                    (0.035, 0.07),
                    (0.030, 0.70),
                    (0.46, 0.725),
                    (0.46, 0.765),
                    (0.0, 0.765),
                ],
                20,
                at,
                WHITE,
            )));
            parts.push(limb(
                &[
                    [at[0], DECK + 0.7, at[2], 0.024],
                    [at[0], DECK + 2.45, at[2], 0.020],
                ],
                [8, 2],
                WHITE,
            ));
            parts.push(
                canopy(
                    1.02,
                    0.40,
                    12,
                    0.17,
                    [Coat::Cloth(hue), Coat::Cloth(Hue::White)],
                )
                .part(plus(at, [0.0, 2.04, 0.0]), id_quat()),
            );
            parts.push(finial(plus(at, [0.0, 2.42, 0.0]), 0.22));
            parts.extend(lemonade(plus(at, [0.16, 0.765, -0.14])));
            for turn in [0.7, 2.6] {
                let mut stool = Icing::new();
                stool.stump(
                    Coat::Cloth(hue),
                    [0.34, 0.09, 0.34],
                    [0.0, 0.47, 0.0],
                    id_quat(),
                    0.2,
                );
                let mut leg = Icing::new();
                leg.bar(WHITE, [0.18, 0.0, 0.0], [0.08, 0.44, 0.0], 0.030);
                stool.round(&leg, 4, 0.4);
                let by = turned(quat_y(turn), [0.0, 0.0, -0.80]);
                parts.push(stool.part(plus(at, by), quat_y(turn)));
            }
        }
        parts.push(bench(1.55).part([e * 5.35, DECK, -2.25], quat_y(0.0)));
        parts.extend(lamp_post(
            [e * 6.35, DECK, EDGE[0] + 0.34],
            3.25,
            0.0,
            Some(3.25),
        ));
        parts.extend(tub([e * 6.22, DECK, 1.95], 0.27, Coat::Bloom, [0.46, 0.95]));
        parts.extend(tub(
            [e * 2.15, DECK, 1.75],
            0.25,
            Coat::Paint(Hue::White),
            [0.42, 0.86],
        ));
    }
    // From lamp to roof to roof to lamp: bulbs; behind them pennants.
    let one = [bulb(0.050)];
    let flags = pennants(0.18, 0.26);
    let lamp = |e: f32| [e * 6.35, DECK + 3.42, EDGE[0] + 0.34];
    let left = [ICES.x, ICES.eaves() + 1.86, BACK];
    let right = [LEMONS.x, LEMONS.eaves() + 1.84, BACK];
    let middle = [0.0, SHELLS.eaves() + 2.32, BACK];
    let mut lines = Icing::new();
    lines.set(
        &strung(lamp(-1.0), left, 0.42, 9, &one),
        [0.0; 3],
        id_quat(),
    );
    lines.set(
        &strung(lamp(1.0), right, 0.42, 9, &one),
        [0.0; 3],
        id_quat(),
    );
    lines.set(&strung(left, middle, 0.42, 9, &flags), [0.0; 3], id_quat());
    lines.set(&strung(middle, right, 0.42, 9, &flags), [0.0; 3], id_quat());
    parts.push(lines.here());
    parts.extend(gull([-5.75, DECK, -3.05], 2.2));
    parts.push(
        scallops(1.2, 0.10, 8, [WHITE; 2]).part([0.0, SHELLS.eaves() + 0.30, -1.10], id_quat()),
    );
    parts
}

fn build_tree() -> Generator {
    let mut parts = deck();
    for stall in [ICES, SHELLS, LEMONS] {
        parts.extend(stall.build());
    }
    parts.extend(roofs());
    parts.extend(goods());
    parts.extend(promenade());
    let root = parts.remove(0);
    nest(root, bound(parts))
}
