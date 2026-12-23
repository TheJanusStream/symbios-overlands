//! Lifeguard tower - a resort secondary (#972): the pavilion on stilts from
//! which the bathers are counted. Eight sides of sky blue under a roof cut
//! like a parasol in lemon and white, a gallery with balusters all round it,
//! scalloped arches between its legs. A flag flies, a bell hangs, a lifebelt
//! as large as its keeper is on the wall, boards wait in the shade below.
//!
//! It looks to the water; its stairs come up from the land.

use std::f32::consts::{FRAC_PI_8, PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    boss, cut_round, firm, footing_disc, id_quat, limb, nest, plus, quat_mul, quat_x, quat_y,
    quat_z, slab, thrown, tipped, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::RESORT_BAND;
use super::beach::{bulb, canopy, flag, heap, pennants, strung};
use super::coats::{CORAL, Coat, Hue, LEMON, TURQUOISE, WHITE};
use super::domes::{finial, fringe, ring};
use super::figures::{gull, lifebelt};
use super::icing::{
    Arch, Awning, Head, Icing, balustrade, bound, door, knob, rail, shell, starfish, waves, window,
};

pub struct LifeguardTower;

impl CatalogueEntry for LifeguardTower {
    fn slug(&self) -> &'static str {
        "lifeguard_tower"
    }
    fn name(&self) -> &'static str {
        "Lifeguard Tower"
    }
    fn description(&self) -> &'static str {
        "A sky-blue pavilion on white stilts, its roof a lemon parasol, a gallery all round."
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
    fn site(&self) -> SitePreference {
        SitePreference::Shore
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 28.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const CLEARANCE: f32 = 5.5;
/// The gallery's floor, its corners' distance and the room's.
const DECK: f32 = 2.40;
const OUT: f32 = 2.55;
const ROOM: f32 = 1.50;
/// The room's height from the gallery to the eaves.
const HIGH: f32 = 2.30;

/// How near the middle of a side is whose corners are `r` away.
fn near(r: f32) -> f32 {
    r * FRAC_PI_8.cos()
}

/// Eight sides `r` out with a flat one to the front.
fn eight(line: &[(f32, f32)], foot: [f32; 3], coat: Coat) -> Generator {
    tipped(cut_round(line, 8, foot, coat), quat_y(FRAC_PI_8))
}

/// Legs, arches between them, the gallery's floor.
fn stand() -> Vec<Generator> {
    let mut parts = vec![firm(eight(
        &[
            (0.0, 0.0),
            (OUT - 0.10, 0.0),
            (OUT, 0.08),
            (OUT, 0.17),
            (0.0, 0.17),
        ],
        [0.0, DECK - 0.17, 0.0],
        Coat::Lying(Hue::Deck, 0.14),
    ))];
    parts.push(footing_disc(1.95, CLEARANCE));
    // The legs lean in as they rise.
    for i in 0..8 {
        let turn = TAU * (i as f32 + 0.5) / 8.0;
        let at = |r: f32, y: f32| [r * turn.sin(), y, r * turn.cos()];
        let [a, b] = [at(2.62, -0.9), at(2.18, DECK - 0.14)];
        parts.push(firm(limb(
            &[[a[0], a[1], a[2], 0.105], [b[0], b[1], b[2], 0.085]],
            [8, 2],
            WHITE,
        )));
    }
    let mut side = Icing::new();
    let r = 2.24;
    let long = 2.0 * r * FRAC_PI_8.sin();
    side.set(
        &Arch {
            long: long - 0.06,
            wide: long - 0.30,
            spring: DECK - 1.02,
            top: DECK - 0.20,
            thick: 0.07,
            head: Head::Foils(5),
        }
        .draw(WHITE, Coat::Paint(Hue::Aqua)),
        [0.0, 0.0, -near(r)],
        id_quat(),
    );
    // A wave runs round the edge of the floor.
    side.block(
        TURQUOISE,
        [2.0 * (OUT + 0.02) * FRAC_PI_8.sin(), 0.20, 0.03],
        [0.0, DECK - 0.105, -near(OUT) - 0.018],
    );
    side.set(
        &waves(WHITE, 2.0 * OUT * FRAC_PI_8.sin() - 0.04, 0.155, 7),
        [0.0, DECK - 0.105, -near(OUT) - 0.036],
        id_quat(),
    );
    let mut all = Icing::new();
    all.round(&side, 8, 0.0);
    // Crossed rods under it.
    let mut rod = Icing::new();
    rod.bar(WHITE, [2.40, 0.22, 0.0], [-2.24, DECK - 0.42, 0.0], 0.045);
    all.round(&rod, 4, FRAC_PI_8);
    parts.push(all.here());
    parts
}

/// The gallery's balustrade, open toward the stairs.
fn gallery() -> Vec<Generator> {
    let long = 2.0 * (OUT - 0.14) * FRAC_PI_8.sin();
    let near = near(OUT - 0.14);
    let one = balustrade(WHITE, long - 0.15, 0.95, false);
    let mut post = Icing::new();
    post.block(WHITE, [0.15, 1.06, 0.15], [0.0, 0.53, -(OUT - 0.14)]);
    post.set(
        &knob(TURQUOISE, 0.095),
        [0.0, 1.14, -(OUT - 0.14)],
        id_quat(),
    );
    let mut all = Icing::new();
    all.round(&post, 8, FRAC_PI_8);
    let mut parts = Vec::new();
    for i in 0..8 {
        if i == 4 {
            continue;
        }
        let turn = quat_y(TAU * i as f32 / 8.0);
        let at = turned(turn, [0.0, 0.0, -near]);
        all.set(&one, at, turn);
        parts.push(rail(
            long,
            0.95,
            plus(at, [0.0, DECK, 0.0]),
            TAU * i as f32 / 8.0,
        ));
    }
    parts.push(all.part([0.0, DECK, 0.0], id_quat()));
    parts
}

/// The room, its windows and its parasol of a roof.
fn room() -> Vec<Generator> {
    let wall = near(ROOM);
    let mut parts = vec![firm(eight(
        &[(0.0, 0.0), (ROOM, 0.0), (ROOM, HIGH), (0.0, HIGH)],
        [0.0, DECK - 0.01, 0.0],
        Coat::Lying(Hue::Sky, 0.13),
    ))];
    let mut trim = Icing::new();
    let mut corner = Icing::new();
    corner.block(WHITE, [0.11, HIGH, 0.11], [0.0, HIGH / 2.0, -ROOM + 0.01]);
    trim.round(&corner, 8, FRAC_PI_8);
    let mut foot = Icing::new();
    let side = 2.0 * ROOM * FRAC_PI_8.sin();
    foot.block(WHITE, [side, 0.16, 0.05], [0.0, 0.08, -wall - 0.018]);
    foot.block(WHITE, [side, 0.13, 0.06], [0.0, HIGH - 0.10, -wall - 0.018]);
    trim.round(&foot, 8, 0.0);
    let pane = window([0.62, 0.72], Head::Round, 2, None);
    for i in [1, 2, 3, 5, 6, 7] {
        let turn = quat_y(TAU * i as f32 / 8.0);
        trim.set(
            &pane,
            plus(turned(turn, [0.0, 0.0, -wall]), [0.0, 0.86, 0.0]),
            turn,
        );
    }
    // To the sea one wide window under a little awning.
    trim.set(
        &window([0.86, 0.86], Head::Flat, 2, None),
        [0.0, 0.90, -wall],
        id_quat(),
    );
    trim.set(
        &Awning {
            wide: 1.16,
            out: 0.62,
            fall: 0.26,
            skirt: 0.13,
            stripes: 7,
            coats: [Coat::Cloth(Hue::Coral), Coat::Cloth(Hue::White)],
        }
        .draw(),
        [0.0, 2.10, -wall - 0.02],
        id_quat(),
    );
    trim.set(
        &door([0.82, 1.92], Head::Flat, TURQUOISE),
        [0.0, 0.0, wall],
        quat_y(PI),
    );
    parts.push(trim.part([0.0, DECK, 0.0], id_quat()));
    // The roof: gores that reach over the gallery, a scalloped rim.
    let eaves = DECK + HIGH - 0.03;
    parts.push(
        canopy(2.52, 1.30, 16, 0.34, [LEMON, WHITE]).part([0.0, eaves, 0.0], quat_y(TAU / 32.0)),
    );
    parts.push(firm(thrown(
        &[
            (0.0, 0.0),
            (2.30, 0.0),
            (1.55, 0.72),
            (0.70, 1.14),
            (0.0, 1.22),
        ],
        24,
        [0.0, eaves, 0.0],
        WHITE,
    )));
    let top = eaves + 1.27;
    parts.push(ring([0.0, top - 0.04, 0.0], 0.20, [0.10, 0.12], 16));
    parts.push(cut_round(
        &[(0.0, 0.0), (0.19, 0.0), (0.19, 0.34), (0.0, 0.34)],
        16,
        [0.0, top + 0.05, 0.0],
        Coat::Paint(Hue::Sky),
    ));
    parts.push(fringe(
        [0.0, top + 0.43, 0.0],
        0.30,
        0.10,
        12,
        [LEMON, WHITE],
    ));
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.305, 0.0),
            (0.12, 0.20),
            (0.05, 0.34),
            (0.0, 0.36),
        ],
        16,
        [0.0, top + 0.40, 0.0],
        TURQUOISE,
    ));
    parts.push(finial([0.0, top + 0.72, 0.0], 0.42));
    parts
}

/// The stairs from the land: treads on two strings, a rail either side.
fn stairs() -> Vec<Generator> {
    const TREADS: usize = 6;
    const TREAD: f32 = 0.34;
    let edge = near(OUT) - 0.03;
    let rise = DECK / (TREADS as f32 + 1.0);
    let mut parts = Vec::new();
    for i in 0..TREADS {
        let y = DECK - rise * (i as f32 + 1.0);
        parts.push(firm(slab(
            [1.16, 0.085, TREAD + 0.05],
            [0.0, y - 0.0425, edge + TREAD * (i as f32 + 0.5)],
            Coat::Lying(Hue::Deck, 0.13),
        )));
    }
    let foot = edge + TREAD * (TREADS as f32 + 0.35);
    let mut w = Icing::new();
    let slant = (DECK / (foot - edge)).atan();
    for e in [-1.0, 1.0] {
        let x = e * 0.60;
        let long = (DECK * DECK + (foot - edge).powi(2)).sqrt();
        w.block_turned(
            WHITE,
            [0.055, 0.24, long],
            [x, DECK / 2.0 - 0.13, (edge + foot) / 2.0],
            quat_x(slant),
        );
        w.bar(
            WHITE,
            [x, DECK + 0.92, edge + 0.05],
            [x, 0.98, foot - 0.02],
            0.070,
        );
        let n = 9;
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let [y, z] = [DECK * (1.0 - t), edge + (foot - edge) * t];
            w.block(WHITE, [0.040, 0.98, 0.040], [x, y + 0.44, z]);
        }
        w.stump(WHITE, [0.17, 1.10, 0.17], [x, 0.52, foot], id_quat(), 0.0);
        w.set(&knob(TURQUOISE, 0.10), [x, 1.16, foot], id_quat());
        w.block(TURQUOISE, [0.19, 0.05, 0.19], [x, 0.86, foot]);
    }
    parts.push(w.here());
    for e in [-1.0, 1.0] {
        parts.push(firm(limb(
            &[
                [e * 0.60, DECK + 0.80, edge + 0.05, 0.02],
                [e * 0.60, 0.86, foot - 0.02, 0.02],
            ],
            [5, 2],
            WHITE,
        )));
    }
    parts
}

/// What the watch needs: belt, bell, megaphone, boards, the flag.
fn watch() -> Vec<Generator> {
    let mut parts = Vec::new();
    // The great belt on the gallery's front, and a shell under the window.
    parts.extend(lifebelt([0.0, DECK + 0.47, -near(OUT) + 0.02], 0.40, CORAL));
    // The flag of a watched beach, red over yellow, on a mast at the corner.
    let turn = TAU * 1.5 / 8.0;
    let [mx, mz] = [-(OUT - 0.02) * turn.sin(), -(OUT - 0.02) * turn.cos()];
    parts.push(limb(
        &[[mx, DECK - 0.9, mz, 0.042], [mx, 7.30, mz, 0.026]],
        [8, 2],
        WHITE,
    ));
    parts.push(boss([0.065; 3], [6, 10], [mx, 7.34, mz], Coat::Gold));
    parts.push(flag(1.25, 0.86, [CORAL, LEMON]).part([mx, 7.20, mz], quat_y(2.75)));
    // Pennants from its head down to the roof, bulbs along the eaves.
    let mut lines = Icing::new();
    lines.set(
        &strung(
            [mx, 6.25, mz],
            [0.0, DECK + HIGH + 1.72, 0.0],
            0.12,
            8,
            &pennants(0.17, 0.24),
        ),
        [0.0; 3],
        id_quat(),
    );
    let one = bulb(0.052);
    let mut hung = Icing::new();
    // Each at a seam of the canopy, in the notch between two tongues.
    hung.set(&one, [0.0, DECK + HIGH - 0.165, -2.555], id_quat());
    lines.round(&hung, 16, 0.0);
    parts.push(lines.here());
    // The bell by the stairs.
    let bell = [0.80, DECK + 1.62, 2.02];
    let mut arm = Icing::new();
    arm.bar(
        WHITE,
        plus(bell, [0.18, -1.65, 0.0]),
        plus(bell, [0.18, 0.34, 0.0]),
        0.075,
    );
    arm.bar(
        WHITE,
        plus(bell, [0.20, 0.28, 0.0]),
        plus(bell, [-0.10, 0.28, 0.0]),
        0.055,
    );
    arm.bar(
        TURQUOISE,
        plus(bell, [0.17, 0.02, 0.0]),
        plus(bell, [0.0, 0.27, 0.0]),
        0.035,
    );
    arm.bar(
        Coat::Rope,
        plus(bell, [0.0, 0.05, 0.0]),
        plus(bell, [0.0, -0.46, 0.0]),
        0.020,
    );
    parts.push(arm.here());
    parts.push(thrown(
        &[
            (0.0, 0.25),
            (0.035, 0.24),
            (0.065, 0.19),
            (0.080, 0.08),
            (0.125, 0.0),
            (0.0, 0.03),
        ],
        16,
        bell,
        Coat::Brass,
    ));
    // The lamp under the eaves, over the head of the stairs.
    let lamp = [-0.72, DECK + 1.98, 2.05];
    let mut hook = Icing::new();
    hook.bar(
        Coat::Iron,
        plus(lamp, [0.0, 0.10, 0.0]),
        plus(lamp, [0.0, 0.36, 0.0]),
        0.018,
    );
    hook.stump(
        TURQUOISE,
        [0.19, 0.08, 0.19],
        plus(lamp, [0.0, 0.12, 0.0]),
        id_quat(),
        0.6,
    );
    parts.push(hook.here());
    parts.push(lit(
        boss([0.115; 3], [8, 12], lamp, Coat::Globe),
        Lamp::Bulb { over: 1.98 },
    ));
    // Boards in the shade, leaning in their rack; one is out by the legs.
    let board = |hue: Hue| {
        let mut w = Icing::new();
        let half = [
            [0.0, 0.0],
            [0.17, 0.10],
            [0.245, 0.55],
            [0.25, 1.15],
            [0.19, 1.75],
            [0.0, 2.15],
        ];
        let mut line = half.to_vec();
        line.extend(half[1..5].iter().rev().map(|[x, y]| [-x, *y]));
        for z in [-0.03, 0.03] {
            w.sheet(Coat::Paint(hue), &line, z);
        }
        for x in [-0.13, 0.13] {
            w.block(WHITE, [0.035, 1.40, 0.075], [x, 0.98, 0.0]);
        }
        w.block(WHITE, [0.46, 0.09, 0.082], [0.0, 0.62, 0.0]);
        w.set(&starfish(0.10, WHITE), [0.0, 1.55, -0.03], id_quat());
        w
    };
    for (i, hue) in [Hue::Coral, Hue::Turquoise, Hue::Lemon]
        .into_iter()
        .enumerate()
    {
        let at = [-0.62 + 0.62 * i as f32, 0.15, -0.55 + 0.05 * i as f32];
        parts.push(board(hue).part(at, quat_mul(quat_y(0.12), quat_x(0.16))));
    }
    let mut rack = Icing::new();
    for (y, z) in [(0.10, -0.62), (1.62, -0.23)] {
        rack.bar(WHITE, [-1.10, y, z], [1.10, y, z], 0.07);
    }
    for e in [-1.0, 1.0] {
        rack.bar(WHITE, [e * 1.06, 0.0, -0.62], [e * 1.06, 1.70, -0.18], 0.07);
        rack.bar(WHITE, [e * 1.06, 0.0, 0.45], [e * 1.06, 1.60, -0.18], 0.064);
    }
    parts.push(rack.here());
    parts.push(
        shell(0.34, 9, [Coat::Paint(Hue::Shell), WHITE], Coat::Gold)
            .part([0.0, DECK + HIGH + 0.06, -2.30], quat_x(-0.40)),
    );
    let mut horn = Icing::new();
    horn.stump(
        Coat::Brass,
        [0.15, 0.34, 0.15],
        [0.0, 0.0, 0.0],
        quat_z(PI / 2.0),
        0.72,
    );
    parts.push(horn.part([0.72, DECK + 1.02, -near(OUT - 0.14)], quat_y(0.5)));
    parts.extend(gull([-1.42, DECK + 0.935, -1.72], 0.8));
    parts.push(heap([3.2, 3.1], 0.21));
    parts
}

fn build_tree() -> Generator {
    let mut parts = stand();
    // The floor is turned to lay a side to the front, and what hung on it
    // would turn with it.
    parts.swap(0, 1);
    parts.extend(gallery());
    parts.extend(room());
    parts.extend(stairs());
    parts.extend(watch());
    let root = parts.remove(0);
    nest(root, bound(parts))
}
