//! Parasol Bar - a resort secondary one walks into (#2174). A beach umbrella
//! ten metres across, coral and white, set down over eight low walls: arches
//! of many foils look out to all sides, and two louvred leaves open for who
//! comes. Its mast stands in a tank of fish, the bar runs round the tank,
//! and whoever keeps the house stands between the two. Round the walls one
//! sits on rose cushions, hangs in a striped sling or lies in the hammock.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8, PI, TAU};

use crate::items::indoors::{OVER, Opening, Swing, Wall, burning, hung, keeper, massed, stoop};
use crate::items::util::{
    bed, boss, carried, cushion, cut_round, drum, firm, footing, footing_disc, glow, helix, hoop,
    id_quat, limb, nest, plus, prim, quat_mul, quat_x, quat_y, quat_z, round, seat, slab, steady,
    thrown, tipped, turning, turns,
};
use crate::making::light::{Lamp, lit};
use crate::making::wrought::arc;
use crate::pds::Generator;
use crate::seeded::{ProsperityBand, ThemeArchetype};
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::RESORT_BAND;
use super::beach::{bench, bulb, strung, tub};
use super::coats::{CORAL, Coat, Hue, LEMON, TURQUOISE, WHITE};
use super::domes::finial;
use super::drift::fish;
use super::figures::lifebelt;
use super::icing::{Arch, Head, Icing, basis, bound, column, knob, row, scallops, shell};

pub struct ParasolBar;

impl CatalogueEntry for ParasolBar {
    fn slug(&self) -> &'static str {
        "parasol_bar"
    }
    fn name(&self) -> &'static str {
        "Parasol Bar"
    }
    fn description(&self) -> &'static str {
        "Walk in under a giant beach umbrella: a round bar about a tank of fish, slings to hang in, and a hammock."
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
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 24.0,
        }
    }

    fn walk_in(&self) -> Option<f32> {
        Some(FLOOR - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const CLEARANCE: f32 = 6.4;
/// The floor over the ground. All heights below are over the floor.
/// More than 0.3: nearer to the land than that, whoever lives here is stood on the land
/// under the floor.
const FLOOR: f32 = 0.34;
/// From the middle to the faces of the eight walls, how thick they are, and
/// how long each is.
const OUT: f32 = 4.45;
const THICK: f32 = 0.18;
const SIDE: f32 = 2.0 * OUT * 0.414_213_57;
/// The ledge under the arches, the foot of the frieze over them, its top.
const LEDGE: f32 = 0.95;
const FRIEZE: f32 = 2.62;
const WALL: f32 = 3.22;
/// The umbrella's line, from its edge up to its mast.
const LINE: [[f32; 2]; 4] = [[5.5, 2.85], [4.2, 3.75], [2.3, 4.65], [0.12, 5.15]];
const GORES: usize = 16;
/// The way in: how wide, and the height of its leaves.
const DOOR: f32 = 1.36;
const LEAF: f32 = 2.20;
/// The bar's top: from and to, and how high.
const BAR: [f32; 2] = [1.42, 1.90];
const TOP: f32 = 1.08;

/// What is drawn on the wall before the origin, at the `k`th of the eight.
fn side(k: usize, parts: Vec<Generator>) -> Vec<Generator> {
    carried(parts, [0.0, FLOOR, 0.0], quat_y(FRAC_PI_4 * k as f32), 1.0)
}

/// Where the umbrella's cloth is at `r` from its mast.
fn cloth_at(r: f32) -> f32 {
    LINE.windows(2)
        .find(|pair| r >= pair[1][0])
        .map_or(LINE[3][1], |pair| {
            let [[r0, y0], [r1, y1]] = [pair[0], pair[1]];
            y0 + (r0 - r) / (r0 - r1) * (y1 - y0)
        })
}

/// How far the cloth one sees from within hangs under the one without.
const LOFT: f32 = 0.11;

/// One stretch of one gore before the origin, from the first of two points,
/// each how far out and how high, in to the second, and `down` under it.
fn cloth(w: &mut Icing, [[r0, y0], [r1, y1]]: [[f32; 2]; 2], down: f32, coat: Coat) {
    let half = |r: f32| r * (PI / GORES as f32).tan() - 0.0005;
    let [run, rise] = [r0 - r1, y1 - y0];
    let long = run.hypot(rise);
    w.sheet_turned(
        coat,
        &[
            [-half(r0), 0.0],
            [half(r0), 0.0],
            [half(r1), long],
            [-half(r1), long],
        ],
        [0.0, y0 - down, -r0],
        quat_x(run.atan2(rise)),
    );
}

/// A level board before the origin, one of `n` round the mast: from `inner`
/// out to `outer`, its top at `y`, a lip `thick` at either edge.
fn leaf_of_ring([inner, outer]: [f32; 2], y: f32, thick: f32, n: usize, coat: Coat) -> Icing {
    let half = |r: f32| r * (PI / n as f32).tan() - 0.0005;
    let mut w = Icing::new();
    for y in [y, y - thick] {
        w.sheet_turned(
            coat,
            &[
                [-half(outer), outer],
                [half(outer), outer],
                [half(inner), inner],
                [-half(inner), inner],
            ],
            [0.0, y, 0.0],
            quat_x(-FRAC_PI_2),
        );
    }
    for r in [inner, outer] {
        let half = half(r) - 0.001;
        w.sheet(
            coat,
            &[
                [-half, y - thick + 0.002],
                [half, y - thick + 0.002],
                [half, y - 0.002],
                [-half, y - 0.002],
            ],
            -r,
        );
    }
    w
}

/// `parts` drawn before the origin, set round the mast at each of `turns`.
fn about(parts: &[Generator], turns: impl IntoIterator<Item = f32>) -> Vec<Generator> {
    turns
        .into_iter()
        .flat_map(|turn| carried(parts.to_vec(), [0.0; 3], quat_y(turn), 1.0))
        .collect()
}

/// The eight walls: aqua boards to the ledge, arches to all sides but the
/// two at the back that have something to lean on them, a shell-pink frieze.
fn walls() -> Vec<Generator> {
    let aqua = Coat::Lying(Hue::Aqua, 0.16);
    let pink = Coat::Stucco(Hue::Shell);
    let arches = {
        let arch = Arch {
            long: 1.68,
            wide: 1.52,
            spring: 0.76,
            top: FRIEZE - LEDGE,
            thick: 0.10,
            head: Head::Foils(5),
        };
        let mut w = Icing::new();
        w.set(
            &row(&arch.draw(WHITE, TURQUOISE), 2, 1.68),
            [0.0; 3],
            id_quat(),
        );
        w.set(&column(WHITE, 0.050, 0.80), [0.0; 3], id_quat());
        w
    };
    let middle = -OUT + THICK / 2.0;
    let mut parts = Vec::new();
    for k in 0..8 {
        let mut wall = Vec::new();
        // As high as its whole course: a strip left over it would bar the way in.
        let door = [Opening::door(0.0, DOOR, LEDGE + 0.03)];
        let mut course = |foot: f32, tall: f32, openings: &[Opening], out: Coat, inside: Coat| {
            let stones = Wall {
                wide: SIDE - 0.02,
                tall,
                thick: THICK,
                openings,
            }
            .of(out, inside);
            wall.extend(carried(stones, [0.0, foot, -OUT], id_quat(), 1.0));
        };
        course(
            -0.03,
            LEDGE + 0.03,
            if k == 0 { &door } else { &[] },
            aqua,
            aqua,
        );
        course(FRIEZE, WALL - FRIEZE, &[], pink, pink);
        let shut = Coat::Lying(Hue::White, 0.16);
        match k {
            0 => course(
                LEDGE,
                FRIEZE - LEDGE,
                &[Opening::door(0.0, DOOR, LEAF + 0.08 - LEDGE)],
                shut,
                Coat::Stucco(Hue::Cream),
            ),
            3 | 5 => course(LEDGE, FRIEZE - LEDGE, &[], shut, Coat::Stucco(Hue::Cream)),
            _ => {
                wall.push(arches.part([0.0, LEDGE, middle], id_quat()));
                wall.push(firm(slab(
                    [0.06, FRIEZE - LEDGE, 0.06],
                    [0.0, (FRIEZE + LEDGE) / 2.0, middle],
                    WHITE,
                )));
            }
        }
        // The ledge, a board to put a glass on, and the rail under the
        // frieze; the way in goes through the one and not the other.
        let ledge = |x: f32, wide: f32| {
            slab(
                [wide, 0.055, THICK + 0.20],
                [x, LEDGE + 0.004 + 0.006 * (k % 2) as f32, middle],
                Coat::Paint(Hue::Teak),
            )
        };
        if k == 0 {
            let wide = (SIDE - DOOR) / 2.0;
            for e in [-1.0, 1.0] {
                wall.push(ledge(e * (DOOR + wide) / 2.0, wide));
            }
        } else {
            wall.push(ledge(0.0, SIDE));
        }
        parts.extend(side(k, wall));
    }
    // A post at every corner, up to the cloth.
    let corner = (OUT - THICK / 2.0) / FRAC_PI_8.cos();
    let high = cloth_at(corner) - 0.13;
    let mut rails = Icing::new();
    rails.block(
        WHITE,
        [SIDE, 0.10, THICK + 0.10],
        [0.0, FLOOR + FRIEZE + 0.01, middle],
    );
    let mut all = Icing::new();
    all.round(&rails, 8, 0.0);
    parts.push(all.here());
    let mut trim = Icing::new();
    for y in [0.10, LEDGE + 0.02, FRIEZE + 0.03] {
        trim.drum(TURQUOISE, [0.185, 0.07], [0.0, y, 0.0], id_quat(), 0.0);
    }
    for (_, turn) in turns(8) {
        let at = round(turn + FRAC_PI_8, corner, FLOOR);
        parts.push(firm(drum(
            0.155,
            high,
            12,
            plus(at, [0.0, high / 2.0, 0.0]),
            WHITE,
        )));
        parts.push(trim.part(at, id_quat()));
    }
    parts
}

/// The umbrella: three rings of gores in coral and white, solid, its ribs
/// and stays beneath, its skirt, its gilded spike.
fn umbrella() -> Vec<Generator> {
    let stripes = [Coat::Cloth(Hue::Coral), Coat::Cloth(Hue::White)];
    let step = TAU / GORES as f32;
    let mut parts = Vec::new();
    // What is solid of it is a board between two cloths.
    let mut w = Icing::new();
    for (i, coat) in stripes.into_iter().enumerate() {
        let mut gore = Icing::new();
        for pair in LINE.windows(2) {
            for down in [0.0, LOFT] {
                cloth(&mut gore, [pair[0], pair[1]], down, coat);
            }
        }
        let mut one = Icing::new();
        one.set(&gore, [0.0; 3], quat_y(step * i as f32));
        w.round(&one, GORES / 2, 0.0);
    }
    for (pair, n) in [(1, GORES), (2, GORES / 2)] {
        let [r0, y0] = LINE[pair];
        let [r1, y1] = LINE[pair + 1];
        let [run, rise] = [r0 - r1, y1 - y0];
        let under = LOFT / 2.0 + 0.01;
        let board = firm(tipped(
            slab(
                [
                    (r0 + r1) * (PI / n as f32).tan() * 1.02,
                    run.hypot(rise) + 0.02,
                    0.03,
                ],
                [0.0, (y0 + y1) / 2.0 - under, -(r0 + r1) / 2.0],
                WHITE,
            ),
            quat_x(run.atan2(rise)),
        ));
        parts.extend(about(&[board], (0..n).map(|k| TAU * k as f32 / n as f32)));
    }
    // The ribs run in the seams, and a stay props each from the mast.
    let mut rib = Icing::new();
    let seam = 1.0 / (step / 2.0).cos();
    for pair in LINE.windows(2) {
        let [a, b] = [pair[0], pair[1]].map(|[r, y]| [0.0, y - LOFT - 0.02, -r * seam]);
        rib.bar(WHITE, a, b, 0.045);
    }
    rib.bar(
        WHITE,
        [0.0, 3.62, -0.10],
        [0.0, cloth_at(2.3) - LOFT - 0.02, -2.3 * seam],
        0.030,
    );
    w.round(&rib, GORES, step / 2.0);
    let wide = 2.0 * LINE[0][0] * (step / 2.0).tan();
    let mut skirt = Icing::new();
    for (i, coat) in stripes.into_iter().enumerate() {
        let mut one = Icing::new();
        one.set(
            &scallops(wide, 0.34, 4, [coat; 2]),
            [0.0, LINE[0][1] + 0.02, -LINE[0][0]],
            id_quat(),
        );
        skirt.set(&one, [0.0; 3], quat_y(step * i as f32));
    }
    w.round(&skirt, GORES / 2, 0.0);
    // A cord of bulbs from the mast to every corner post.
    let string = strung(
        [0.0, 3.55, -0.10],
        [0.0, 3.02, -4.50],
        0.42,
        8,
        &[bulb(0.034)],
    );
    w.round(&string, 8, FRAC_PI_8);
    parts.push(w.part([0.0; 3], id_quat()));
    parts.push(finial([0.0, LINE[3][1] - 0.02, 0.0], 1.05));
    parts
}

/// The two louvred leaves and their frame.
fn entrance() -> Vec<Generator> {
    let face = -OUT + THICK / 2.0;
    let mut parts = Vec::new();
    let wide = DOOR / 2.0 - 0.075;
    let mut leaf = Icing::new();
    for e in [-1.0, 1.0] {
        leaf.block(
            TURQUOISE,
            [0.085, LEAF, 0.050],
            [e * (wide / 2.0 - 0.045), LEAF / 2.0, 0.0],
        );
    }
    for (y, high) in [(0.09, 0.18), (0.86, 0.12), (LEAF - 0.07, 0.13)] {
        leaf.block(TURQUOISE, [wide - 0.16, high, 0.044], [0.0, y, 0.0]);
    }
    leaf.block(WHITE, [wide - 0.16, 0.62, 0.020], [0.0, 0.49, 0.0]);
    let mut slat = Icing::new();
    slat.block_turned(WHITE, [wide - 0.16, 0.095, 0.014], [0.0; 3], quat_x(0.62));
    for i in 0..13 {
        leaf.set(&slat, [0.0, 0.965 + 0.087 * i as f32, 0.0], id_quat());
    }
    let badge = shell(0.22, 7, [Coat::Paint(Hue::Rose), LEMON], Coat::Gold);
    leaf.set(&badge, [0.0, 0.38, -0.012], id_quat());
    leaf.set(&badge, [0.0, 0.38, 0.012], quat_y(PI));
    for e in [-1.0, 1.0] {
        let hinge = [e * (DOOR / 2.0 - 0.065), 0.015, face];
        let mut all = vec![leaf.part(
            plus(hinge, [-e * (wide / 2.0 + 0.005), 0.0, 0.0]),
            id_quat(),
        )];
        for z in [-0.05, 0.05] {
            all.push(slab(
                [0.030, 0.42, 0.036],
                plus(hinge, [-e * (wide - 0.045), 1.12, z]),
                Coat::Gold,
            ));
        }
        parts.push(hung(hinge, LEAF, -e, Swing::Inward, Coat::Brass, all));
        parts.push(slab(
            [0.13, LEAF + 0.12, THICK + 0.14],
            [e * (DOOR / 2.0 + 0.005), (LEAF + 0.12) / 2.0 - 0.01, face],
            WHITE,
        ));
        // A globe beside it, on a bracket.
        let globe = [e * 1.12, 2.02, -OUT - 0.22];
        let mut arm = Icing::new();
        arm.bar(
            TURQUOISE,
            plus(globe, [0.0, -0.17, 0.30]),
            plus(globe, [0.0, -0.15, -0.03]),
            0.045,
        );
        arm.stump(
            TURQUOISE,
            [0.17, 0.07, 0.17],
            plus(globe, [0.0, -0.12, 0.0]),
            quat_x(PI),
            0.4,
        );
        parts.push(arm.here());
        parts.push(boss([0.125; 3], [8, 12], globe, Coat::Globe));
    }
    parts.push(slab(
        [DOOR + 0.26, 0.11, THICK + 0.17],
        [0.0, LEAF + 0.085, face],
        WHITE,
    ));
    // The shell over it.
    let crest = shell(
        0.52,
        9,
        [Coat::Paint(Hue::Peach), Coat::Paint(Hue::Cream)],
        Coat::Gold,
    );
    parts.push(crest.part([0.0, LEAF + 0.13, -OUT - 0.06], id_quat()));
    side(0, parts)
}

/// How much taller than it is drawn the sign stands.
const SIGN: f32 = 1.35;

/// The sign of the house, on the cloth over the door: a glass taller than a
/// child, with a straw, a slice of lemon and an umbrella of its own.
fn sign() -> Vec<Generator> {
    let r = 4.72;
    let foot = [0.0; 3];
    let at = |x: f32, y: f32, z: f32| plus(foot, [x, y, z]);
    let drink = [
        (0.0, 0.52),
        (0.04, 0.52),
        (0.43, 0.96),
        (0.455, 1.00),
        (0.0, 1.00),
    ];
    let glass = [
        (0.0, 0.0),
        (0.30, 0.0),
        (0.30, 0.16),
        (0.10, 0.20),
        (0.035, 0.28),
        (0.035, 0.50),
        (0.07, 0.535),
        (0.0, 0.54),
    ];
    let mut parts = vec![
        cut_round(&glass, 16, foot, WHITE),
        cut_round(&drink, 20, foot, glow([0.95, 0.20, 0.13], 0.55)),
        hoop([0.455, 0.022], [5, 24], at(0.0, 1.005, 0.0), WHITE),
        limb(
            &[
                [foot[0] - 0.05, foot[1] + 0.9, foot[2], 0.030],
                [foot[0] - 0.34, foot[1] + 1.56, foot[2], 0.030],
                [foot[0] - 0.52, foot[1] + 1.64, foot[2], 0.030],
            ],
            [7, 3],
            TURQUOISE,
        ),
    ];
    let mut w = Icing::new();
    // The slice of lemon on the rim, and the little umbrella.
    w.coin(WHITE, [0.235, 0.050], [0.40, 1.06, 0.0]);
    w.coin(LEMON, [0.205, 0.066], [0.40, 1.06, 0.0]);
    let mut pip = Icing::new();
    pip.block(WHITE, [0.014, 0.19, 0.074], [0.0, 0.10, 0.0]);
    let mut pips = Icing::new();
    pips.dialled(&pip, 6);
    w.set(&pips, [0.40, 1.06, 0.0], id_quat());
    let mut shade = Icing::new();
    for i in 0..8 {
        let mut gore = Icing::new();
        gore.petal(
            [Coat::Paint(Hue::Rose), WHITE][i % 2],
            &[[0.01, 0.16, 0.004], [0.30, 0.0, 0.125]],
        );
        shade.set(&gore, [0.0; 3], quat_y(TAU * i as f32 / 8.0));
    }
    shade.bar(WHITE, [0.0, -0.62, 0.0], [0.0, 0.20, 0.0], 0.020);
    w.set(&shade, [0.16, 1.46, -0.10], quat_z(-0.34));
    parts.push(w.part(foot, id_quat()));
    let on = [0.0, FLOOR + cloth_at(r) - 0.06, -r];
    carried(parts, on, id_quat(), SIGN)
}

/// The tank in the middle: a turquoise foot, eight panes in gilt, a reef
/// with a light in its heart, two shoals that go round it, the lid, and the
/// umbrella's mast on the lid.
fn tank() -> Vec<Generator> {
    const R: f32 = 0.56;
    const GLASS: [f32; 2] = [0.94, 2.14];
    let at = |y: f32| [0.0, FLOOR + y, 0.0];
    let foot = [
        (0.0, 0.0),
        (R + 0.03, 0.0),
        (R + 0.03, 0.12),
        (R - 0.03, 0.18),
        (R - 0.03, 0.78),
        (R + 0.05, 0.86),
        (R + 0.05, GLASS[0]),
        (0.0, GLASS[0]),
    ];
    let lid = [
        (0.0, 0.0),
        (R + 0.05, 0.0),
        (R + 0.05, 0.09),
        (R - 0.05, 0.17),
        (0.26, 0.24),
        (0.13, 0.40),
        (0.0, 0.40),
    ];
    let mut parts = vec![
        firm(cut_round(&foot, 24, at(0.0), TURQUOISE)),
        firm(cut_round(&lid, 24, at(GLASS[1]), WHITE)),
        cushion(
            [R - 0.05, 0.11, R - 0.05],
            [1.0; 2],
            [6, 18],
            at(GLASS[0] + 0.01),
            Coat::Sand,
        ),
        // What lights it hangs under its lid, over the reef.
        lit(
            drum(
                R - 0.12,
                0.05,
                18,
                at(GLASS[1] - 0.015),
                glow([0.56, 0.90, 0.92], 1.5),
            ),
            Lamp::Bulb { over: 2.0 },
        ),
        // The water: a heart of it that glows a little, before which one sees
        // whatever swims.
        drum(
            0.37,
            GLASS[1] - GLASS[0] - 0.05,
            24,
            at((GLASS[0] + GLASS[1]) / 2.0),
            glow([0.030, 0.38, 0.46], 0.80),
        ),
        // The mast, with a ribbon wound round it.
        firm(drum(0.075, 2.65, 12, at(3.80), WHITE)),
        prim(
            helix(0.072, 0.022, 0.42, 5.6, 14, CORAL.into()),
            at(3.72),
            id_quat(),
        ),
    ];
    let mut w = Icing::new();
    // Corals on the sand, in three colours, and weed.
    let mut twig = |hue: Hue, high: f32, spots: &[[f32; 3]]| {
        let coat = Coat::Paint(hue);
        let mut one = Icing::new();
        one.bar(coat, [0.0, -0.03, 0.0], [0.0, high, 0.0], 0.032);
        for (e, y) in [(-1.0, 0.25), (1.0, 0.45)] {
            one.bar(
                coat,
                [0.0, high * y, 0.0],
                [e * 0.09, high * (y + 0.42), 0.03 * e],
                0.024,
            );
        }
        for &[turn, out, y] in spots {
            w.set(&one, round(turn, out, GLASS[0] + y), quat_y(turn));
        }
    };
    twig(
        Hue::Coral,
        0.36,
        &[[0.2, 0.455, 0.06], [2.3, 0.455, 0.06], [4.4, 0.455, 0.06]],
    );
    twig(
        Hue::Lemon,
        0.22,
        &[[0.9, 0.455, 0.06], [3.0, 0.455, 0.06], [5.1, 0.455, 0.06]],
    );
    twig(
        Hue::Rose,
        0.28,
        &[[1.6, 0.455, 0.06], [3.7, 0.455, 0.06], [5.8, 0.455, 0.06]],
    );
    // The posts of its eight panes.
    let mut post = Icing::new();
    post.block(
        Coat::Gold,
        [0.026, GLASS[1] - GLASS[0], 0.026],
        [0.0, (GLASS[0] + GLASS[1]) / 2.0, -R],
    );
    w.round(&post, 8, FRAC_PI_8);
    // Shells under the rim, gilt bands.
    let mut badge = Icing::new();
    badge.set(
        &shell(0.17, 5, [WHITE, LEMON], Coat::Gold),
        [0.0, 0.42, -R + 0.015],
        id_quat(),
    );
    w.round(&badge, 8, 0.0);
    parts.push(w.part(at(0.0), id_quat()));
    for y in GLASS {
        parts.push(hoop([R + 0.05, 0.020], [6, 28], at(y), Coat::Gold));
    }
    let hues = [
        [CORAL, WHITE],
        [LEMON, Coat::Paint(Hue::Deep)],
        [Coat::Paint(Hue::Rose), LEMON],
        [WHITE, CORAL],
    ];
    for (i, [y, out, rate]) in [[1.40_f32, 0.47, 15.0], [1.82, 0.46, -11.0]]
        .into_iter()
        .enumerate()
    {
        let mut shoal = Icing::new();
        // Hung by its tail it looks down: tipped over, its head goes first.
        let ahead = -rate.signum();
        for k in 0..6 {
            let [skin, fins] = hues[(k % 3 + i) % 4];
            let long = 0.29;
            let y = 0.075 * ((k * 2) % 5) as f32 - 0.15;
            let mut one = Icing::new();
            one.set(
                &fish(long, skin, fins),
                [-ahead * 0.5 * long, y, -out],
                quat_z(ahead * FRAC_PI_2),
            );
            // The wire it swims on, no more to be seen than in any clockwork.
            one.bar(TURQUOISE, [0.0, y, -0.35], [0.0, y, -out], 0.007);
            shoal.set(
                &one,
                [0.0; 3],
                quat_y(TAU * (k as f32 + 0.3 * i as f32) / 6.0),
            );
        }
        parts.push(turning(
            drum(0.03, 0.03, 6, at(y), Coat::Paint(Hue::Shell)),
            [0.0, 1.0, 0.0],
            steady(rate),
            vec![shoal.part(at(y), id_quat())],
        ));
    }
    parts
}

/// The bar round the tank, open at the back for who keeps it, the rack of
/// bottles over it, what stands on it, the stools before it.
fn bar() -> Vec<Generator> {
    const N: usize = 12;
    let step = TAU / N as f32;
    let round_bar = || (0..N).filter(|i| *i != N / 2).map(move |i| step * i as f32);
    let [inner, outer] = BAR;
    let front = outer - 0.13;
    let long = 2.0 * front * (step / 2.0).tan();
    let mut panel = Icing::new();
    panel.set(
        &scallops(long, 0.15, 4, [WHITE, CORAL]),
        [0.0, TOP - 0.05, -front - 0.014],
        id_quat(),
    );
    panel.set(
        &shell(
            0.21,
            7,
            [Coat::Paint(Hue::Shell), Coat::Paint(Hue::Cream)],
            Coat::Gold,
        ),
        [0.0, 0.42, -front - 0.01],
        id_quat(),
    );
    panel.block(
        TURQUOISE,
        [long + 0.02, 0.12, 0.05],
        [0.0, 0.06, -front - 0.012],
    );
    panel.set(
        &leaf_of_ring(BAR, TOP, 0.055, N, Coat::Paint(Hue::Teak)),
        [0.0; 3],
        id_quat(),
    );
    let mut parts = Vec::new();
    for turn in round_bar() {
        let i = (turn / step).round() as usize;
        // Two that meet end at two heights: their corners lie in each other.
        let high = TOP - 0.012 - 0.008 * (i % 2) as f32;
        let one = [
            firm(slab(
                [long, high, front - inner - 0.03],
                [
                    0.0,
                    high / 2.0 - 0.01 * (i % 2) as f32,
                    -(front + inner + 0.03) / 2.0,
                ],
                Coat::Upright(Hue::Aqua, 0.12),
            )),
            panel.here(),
        ];
        parts.extend(about(&one, [turn]));
    }

    // The rack: a white ring on brass rods, bottles on it, glasses under it.
    let rack = 2.16;
    let mut shelf = leaf_of_ring([1.50, 1.84], rack + 0.02, 0.045, N, WHITE);
    shelf.set(
        &scallops(2.0 * 1.84 * (step / 2.0).tan(), 0.10, 5, [TURQUOISE, WHITE]),
        [0.0, rack - 0.01, -1.85],
        id_quat(),
    );
    let mut w = Icing::new();
    w.round(&shelf, N, 0.0);
    for i in 0..6 {
        let turn = TAU * (i as f32 + 0.5) / 6.0 + FRAC_PI_2;
        let [x, _, z] = round(turn, 1.58, 0.0);
        w.rod(Coat::Brass, [x, TOP - 0.02, z], [x, rack, z], 0.020, 0.0);
    }
    let glass = [Hue::Deep, Hue::Coral, Hue::Lemon, Hue::Turquoise, Hue::Rose];
    let tall = [0.30, 0.26, 0.32, 0.28, 0.31];
    for (k, hue) in glass.into_iter().enumerate() {
        let high = tall[k];
        let mut one = Icing::new();
        let coat = Coat::Paint(hue);
        one.drum(
            coat,
            [0.046, 0.62 * high],
            [0.0, 0.31 * high, 0.0],
            id_quat(),
            0.0,
        );
        one.drum(
            coat,
            [0.045, 0.16 * high],
            [0.0, 0.70 * high, 0.0],
            id_quat(),
            0.62,
        );
        one.drum(
            coat,
            [0.017, 0.26 * high],
            [0.0, 0.87 * high, 0.0],
            id_quat(),
            0.0,
        );
        one.drum(
            WHITE,
            [0.048, 0.20 * high],
            [0.0, 0.32 * high, 0.0],
            id_quat(),
            0.0,
        );
        for i in 0..4 {
            let turn = TAU * ((i * 5 + (k * 2 + i) % 5) as f32 + 0.5) / 20.0;
            w.set(&one, round(turn, 1.68, rack + 0.014), id_quat());
        }
    }
    // Glasses hung by the foot under it.
    let mut hung = Icing::new();
    hung.drum(
        Coat::Mirror,
        [0.040, 0.080],
        [0.0, -0.125, 0.0],
        quat_x(PI),
        0.25,
    );
    hung.drum(
        Coat::Mirror,
        [0.007, 0.070],
        [0.0, -0.055, 0.0],
        id_quat(),
        0.0,
    );
    hung.drum(
        Coat::Mirror,
        [0.032, 0.008],
        [0.0, -0.028, 0.0],
        id_quat(),
        0.0,
    );
    for (i, turn) in turns(18) {
        if i % 3 != 2 {
            w.set(&hung, round(turn, 1.66, rack + 0.002), id_quat());
        }
    }
    parts.push(w.here());

    // On the bar: lemonades, a pineapple or two, a bowl of lemons.
    for turn in [-0.40_f32, 0.62, 2.0, 4.0] {
        let [x, _, z] = round(-FRAC_PI_2 + turn, 1.74, 0.0);
        parts.push(drink().part([x, TOP - 0.006, z], quat_y(turn)));
    }
    for turn in [-0.95_f32, 1.45, 3.9] {
        parts.push(pineapple().part(round(-FRAC_PI_2 + turn, 1.62, TOP - 0.006), quat_y(turn)));
    }
    let bowl = round(-FRAC_PI_2 + 0.10, 1.62, TOP - 0.006);
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.07, 0.0),
            (0.17, 0.10),
            (0.155, 0.10),
            (0.0, 0.04),
        ],
        16,
        bowl,
        TURQUOISE,
    ));
    let mut heap = Icing::new();
    for (i, turn) in turns(6) {
        heap.set(
            &knob(LEMON, 0.048),
            round(turn, 0.075, 0.10),
            quat_y(i as f32),
        );
    }
    heap.set(&knob(LEMON, 0.050), [0.0, 0.155, 0.0], id_quat());
    parts.push(heap.part(bowl, id_quat()));

    for deg in [-26.0_f32, 26.0, 92.0, 122.0, 238.0, 268.0] {
        parts.extend(carried(stool(), [0.0; 3], quat_y(deg.to_radians()), 1.0));
    }
    carried(parts, [0.0, FLOOR, 0.0], id_quat(), 1.0)
}

/// A stool before the bar, in front of the origin and looking at it.
fn stool() -> Vec<Generator> {
    let at = |y: f32| [0.0, y, -2.26];
    let mut sits = seat(at(0.76), 1);
    sits.transform.rotation = quat_y(PI);
    let mut w = Icing::new();
    w.drum(WHITE, [0.190, 0.05], [0.0, 0.70, 0.0], id_quat(), 0.0);
    w.drum(
        Coat::Paint(Hue::Rose),
        [0.180, 0.045],
        [0.0, 0.745, 0.0],
        id_quat(),
        0.14,
    );
    w.drum(Coat::Brass, [0.030, 0.68], [0.0, 0.35, 0.0], id_quat(), 0.0);
    w.drum(
        Coat::Brass,
        [0.165, 0.018],
        [0.0, 0.26, 0.0],
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::Brass,
        [0.190, 0.045],
        [0.0, 0.022, 0.0],
        id_quat(),
        0.55,
    );
    vec![
        firm(drum(0.045, 0.66, 8, at(0.35), Coat::Paint(Hue::Teak))),
        w.part(at(0.0), id_quat()),
        sits,
    ]
}

/// A glass of something cold with a straw and a slice of lemon.
fn drink() -> Icing {
    let mut w = Icing::new();
    w.drum(
        Coat::Dates,
        [0.034, 0.10],
        [0.0, 0.05, 0.0],
        quat_x(PI),
        0.24,
    );
    w.drum(WHITE, [0.035, 0.016], [0.0, 0.105, 0.0], id_quat(), 0.0);
    w.bar(CORAL, [0.0, 0.08, 0.0], [0.035, 0.20, 0.0], 0.010);
    w.coin(LEMON, [0.030, 0.008], [-0.034, 0.118, 0.0]);
    w
}

/// A pineapple, standing on the origin.
fn pineapple() -> Icing {
    let mut w = Icing::new();
    let skin = Coat::Dates;
    for (i, turn) in [0.0, FRAC_PI_4].into_iter().enumerate() {
        let wide = 0.125 - 0.002 * i as f32;
        for (flip, y) in [(0.0, 0.135), (PI, 0.055)] {
            w.stump(
                skin,
                [wide, 0.11 - 0.004 * i as f32, wide],
                [0.0, y, 0.0],
                quat_mul(quat_y(turn), quat_x(flip)),
                0.34,
            );
        }
    }
    let mut leaf = Icing::new();
    leaf.petal(
        Coat::Leaf,
        &[
            [0.01, 0.17, 0.020],
            [0.05, 0.27, 0.016],
            [0.11, 0.31, 0.001],
        ],
    );
    w.round(&leaf, 6, 0.0);
    let mut inner = Icing::new();
    inner.petal(
        Coat::LightLeaf,
        &[[0.005, 0.18, 0.018], [0.03, 0.36, 0.001]],
    );
    w.round(&inner, 5, 0.4);
    w
}

/// A round white table on one foot with two drinks on it.
fn small_table() -> Vec<Generator> {
    let mut parts = vec![firm(drum(0.35, 0.045, 24, [0.0, 0.722, 0.0], WHITE))];
    let mut w = Icing::new();
    w.drum(TURQUOISE, [0.20, 0.06], [0.0, 0.03, 0.0], id_quat(), 0.7);
    w.drum(TURQUOISE, [0.035, 0.66], [0.0, 0.36, 0.0], id_quat(), 0.0);
    w.drum(TURQUOISE, [0.15, 0.06], [0.0, 0.67, 0.0], quat_x(PI), 0.7);
    w.set(&drink(), [0.14, 0.745, 0.10], id_quat());
    w.set(&drink(), [-0.15, 0.745, 0.04], quat_y(2.0));
    parts.push(w.here());
    parts
}

/// The bench under an arch with its cushions, its table and a wicker chair,
/// drawn before the origin.
fn corner(turn: f32) -> Vec<Generator> {
    let z = -3.97;
    let mut parts = vec![
        firm(slab(
            [3.0, 0.36, 0.50],
            [0.0, 0.18, z],
            Coat::Upright(Hue::Aqua, 0.12),
        )),
        slab([3.04, 0.05, 0.56], [0.0, 0.375, z + 0.01], WHITE),
    ];
    parts.push(cushion(
        [1.47, 0.055, 0.25],
        [0.35, 0.20],
        [6, 16],
        [0.0, 0.445, z + 0.01],
        Coat::Cloth(Hue::Rose),
    ));
    for (x, hue) in [
        (-0.95, Hue::White),
        (0.15, Hue::Lemon),
        (1.10, Hue::Turquoise),
    ] {
        parts.push(tipped(
            cushion(
                [0.27, 0.20, 0.075],
                [0.6, 0.5],
                [6, 14],
                [x, 0.66, z - 0.17],
                Coat::Paint(hue),
            ),
            quat_x(-0.22),
        ));
    }
    let mut sits = seat([0.0, 0.495, z + 0.05], 3);
    sits.transform.rotation = quat_y(PI);
    parts.push(sits);
    parts.extend(carried(
        small_table(),
        [0.10, 0.0, -3.26],
        quat_y(turn),
        1.0,
    ));
    parts
}

/// A chair with a shell for its back, on the origin.
fn armchair() -> Vec<Generator> {
    let mut w = Icing::new();
    let straw = [Coat::Straw, Coat::Paint(Hue::Cream)];
    w.set(
        &shell(0.50, 9, straw, Coat::Gold),
        [0.0, 0.42, 0.225],
        quat_x(0.20),
    );
    w.drum(Coat::Straw, [0.27, 0.10], [0.0, 0.36, 0.0], id_quat(), 0.0);
    w.drum(Coat::Straw, [0.20, 0.32], [0.0, 0.16, 0.0], id_quat(), 0.35);
    w.drum(
        Coat::Paint(Hue::Rose),
        [0.25, 0.06],
        [0.0, 0.43, 0.0],
        id_quat(),
        0.10,
    );
    vec![
        w.here(),
        // What one bumps into, in the heart of its foot.
        firm(drum(0.18, 0.30, 8, [0.0, 0.20, 0.0], Coat::Straw)),
        seat([0.0, 0.47, -0.03], 1),
    ]
}

/// A striped sling that hangs from the ribs `high` over the floor, looking
/// along -Z from the origin.
fn sling(high: f32) -> Vec<Generator> {
    const BACK: [[f32; 2]; 7] = [
        [1.50, 0.40],
        [1.12, 0.37],
        [0.78, 0.29],
        [0.54, 0.15],
        [0.46, -0.04],
        [0.47, -0.24],
        [0.53, -0.40],
    ];
    const STRIPES: usize = 7;
    let wide = 0.72;
    let step = wide / STRIPES as f32;
    let mut w = Icing::new();
    for (i, hue) in [Hue::Turquoise, Hue::White].into_iter().enumerate() {
        let mut stripe = Icing::new();
        for pair in BACK.windows(2) {
            let [y, z] = pair[0];
            let run = [0.0, pair[1][0] - y, pair[1][1] - z];
            let long = run[1].hypot(run[2]);
            let h = step * 0.502;
            stripe.sheet_turned(
                Coat::Cloth(hue),
                &[
                    [-h, -0.004],
                    [h, -0.004],
                    [h, long + 0.004],
                    [-h, long + 0.004],
                ],
                [0.0, y, z],
                basis([1.0, 0.0, 0.0], run),
            );
        }
        let count = [STRIPES.div_ceil(2), STRIPES / 2][i];
        w.set(&row(&stripe, count, 2.0 * step), [0.0; 3], id_quat());
    }
    let teak = Coat::Paint(Hue::Teak);
    let half = wide / 2.0 + 0.05;
    let bar = 1.96;
    w.bar(teak, [-half, 1.50, 0.40], [half, 1.50, 0.40], 0.034);
    w.bar(teak, [-half, 0.53, -0.40], [half, 0.53, -0.40], 0.034);
    w.bar(
        teak,
        [-half - 0.06, bar, 0.0],
        [half + 0.06, bar, 0.0],
        0.045,
    );
    for e in [-1.0, 1.0] {
        let x = e * (half - 0.02);
        w.bar(Coat::Rope, [x, 1.50, 0.40], [x, bar, 0.0], 0.016);
        w.bar(Coat::Rope, [x, 0.53, -0.40], [x, bar, 0.0], 0.016);
        w.bar(Coat::Rope, [x, bar, 0.0], [0.0, bar + 0.42, 0.0], 0.018);
    }
    w.bar(Coat::Rope, [0.0, bar + 0.40, 0.0], [0.0, high, 0.0], 0.026);
    vec![
        w.here(),
        cushion(
            [0.30, 0.055, 0.25],
            [0.6, 0.4],
            [6, 14],
            [0.0, 0.50, -0.10],
            Coat::Cloth(Hue::Rose),
        ),
        firm(slab(
            [0.56, 0.03, 0.34],
            [0.0, 0.485, -0.10],
            Coat::Cloth(Hue::Rose),
        )),
        seat([0.0, 0.55, -0.06], 1),
    ]
}

/// The hammock from post to post before the arches that look out at the
/// back.
fn hammock() -> Vec<Generator> {
    const BAYS: usize = 8;
    let [half, z] = [1.18, -3.62];
    let y = |x: f32| 0.60 + 0.42 * (x / half).powi(2);
    let mut w = Icing::new();
    for (i, hue) in [Hue::Lemon, Hue::White, Hue::Coral, Hue::White, Hue::Lemon]
        .into_iter()
        .enumerate()
    {
        let across = z + 0.165 * (i as f32 - 2.0);
        for k in 0..BAYS {
            let [a, b] = [k, k + 1].map(|k| -half + 2.0 * half * k as f32 / BAYS as f32);
            // Its edges hang less deep than its middle.
            let up = 0.010 * (i as f32 - 2.0).powi(2);
            let run = [b - a, y(b) - y(a), 0.0];
            let long = run[0].hypot(run[1]);
            let lean = quat_mul(basis(run, [0.0, 0.0, 1.0]), id_quat());
            w.sheet_turned(
                Coat::Cloth(hue),
                &[
                    [-0.003, -0.084],
                    [long + 0.003, -0.084],
                    [long + 0.003, 0.084],
                    [-0.003, 0.084],
                ],
                [a, y(a) + up, across],
                lean,
            );
        }
    }
    for e in [-1.0, 1.0] {
        let end = [e * half, y(half) + 0.06, z];
        w.bar(
            Coat::Paint(Hue::Teak),
            plus(end, [0.0, 0.0, -0.44]),
            plus(end, [0.0, 0.0, 0.44]),
            0.040,
        );
        let knot = [e * 1.62, 1.50, -4.08];
        for k in [-2.0, -1.0, 0.0, 1.0, 2.0] {
            w.bar(Coat::Rope, plus(end, [0.0, 0.0, 0.20 * k]), knot, 0.011);
        }
        w.bar(Coat::Rope, knot, [e * 1.84, 1.78, -4.28], 0.028);
    }
    let mut lies = bed([0.0, 0.66, z]);
    lies.transform.rotation = quat_y(FRAC_PI_2);
    vec![
        w.here(),
        firm(slab(
            [1.5, 0.03, 0.50],
            [0.0, 0.575, z],
            Coat::Cloth(Hue::White),
        )),
        cushion(
            [0.14, 0.07, 0.27],
            [0.6, 0.5],
            [6, 14],
            [0.86, 0.90, z],
            Coat::Cloth(Hue::Rose),
        ),
        lies,
    ]
}

/// A board to ride the surf on, `long`, standing on its tail on the origin:
/// a stripe down its middle.
fn board(long: f32, coats: [Coat; 2]) -> Vec<Generator> {
    let half = long / 2.0;
    let at = [0.0, half, 0.0];
    let mut stripes = Icing::new();
    for (share, thick) in [(0.84, 0.052), (0.56, 0.066), (0.26, 0.0715)] {
        stripes.block(coats[1], [0.075, 2.0 * half * share, thick], [0.0; 3]);
    }
    vec![
        cushion([0.255, half, 0.034], [1.0, 1.0], [12, 16], at, coats[0]),
        stripes.part(at, id_quat()),
    ]
}

/// A poster of the season in a white frame, its middle the origin: the sun
/// going down behind a sail.
fn poster() -> Icing {
    let [w2, h2] = [0.48, 0.64];
    let mut w = Icing::new();
    w.block(WHITE, [1.08, 1.40, 0.05], [0.0, 0.0, 0.0]);
    let rect = |x0: f32, x1: f32, y0: f32, y1: f32| [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    let sea = -0.16;
    w.sheet(Coat::Paint(Hue::Peach), &rect(-w2, w2, sea, h2), -0.030);
    w.sheet(
        Coat::Paint(Hue::Turquoise),
        &rect(-w2, w2, -h2, sea),
        -0.030,
    );
    w.sheet(
        Coat::Paint(Hue::Lemon),
        &arc([-0.10, sea], 0.31, [0.0, PI], 15),
        -0.034,
    );
    w.sheet(CORAL, &arc([-0.10, sea], 0.22, [0.0, PI], 13), -0.038);
    for (i, y) in [-0.24, -0.33, -0.44].into_iter().enumerate() {
        let half = 0.30 - 0.07 * i as f32;
        w.sheet(
            Coat::Paint(Hue::Lemon),
            &rect(-0.10 - half, -0.10 + half, y - 0.014, y + 0.014),
            -0.034,
        );
    }
    w.sheet(WHITE, &[[0.16, -0.14], [0.16, 0.42], [0.42, -0.14]], -0.042);
    w.sheet(
        Coat::Paint(Hue::Rose),
        &[[0.13, -0.14], [0.13, 0.30], [-0.03, -0.14]],
        -0.042,
    );
    w.sheet(
        Coat::Paint(Hue::Deep),
        &[[-0.05, -0.17], [0.44, -0.17], [0.34, -0.27], [0.04, -0.27]],
        -0.042,
    );
    w
}

/// The gramophone on its cabinet.
fn gramophone() -> Vec<Generator> {
    let teak = Coat::Paint(Hue::Teak);
    let horn = [
        (0.022, 0.0),
        (0.030, 0.16),
        (0.060, 0.32),
        (0.135, 0.45),
        (0.270, 0.53),
        (0.262, 0.52),
        (0.120, 0.43),
        (0.040, 0.30),
        (0.0, 0.22),
    ];
    vec![
        firm(slab([0.72, 0.74, 0.46], [0.0, 0.37, 0.0], teak)),
        slab([0.78, 0.045, 0.52], [0.0, 0.755, 0.0], WHITE),
        slab([0.60, 0.52, 0.03], [0.0, 0.36, -0.226], Coat::Straw),
        slab([0.44, 0.16, 0.38], [0.0, 0.855, 0.0], teak),
        drum(0.165, 0.020, 20, [-0.02, 0.945, -0.02], Coat::Dark),
        drum(0.055, 0.024, 14, [-0.02, 0.946, -0.02], CORAL),
        limb(
            &[
                [0.17, 0.93, 0.15, 0.020],
                [0.17, 1.10, 0.17, 0.020],
                [0.12, 1.20, 0.10, 0.022],
                [0.08, 1.23, 0.02, 0.024],
            ],
            [7, 3],
            Coat::Gold,
        ),
        tipped(
            thrown(&horn, 18, [0.085, 1.225, 0.04], Coat::Gold),
            quat_mul(quat_y(0.25), quat_x(-1.05)),
        ),
    ]
}

/// A globe in a net of cord, hung from the cloth at `at`, `high` over the
/// floor.
fn globe(turn: f32, out: f32, high: f32) -> Vec<Generator> {
    let at = round(turn, out, FLOOR + high);
    let up = FLOOR + cloth_at(out) - high - FLOOR;
    let r = 0.17;
    let mut w = Icing::new();
    let mut cord = Icing::new();
    for i in 0..5 {
        let [a, b] = [i, i + 1].map(|k| PI * k as f32 / 5.0);
        let on = |a: f32| [1.05 * r * a.sin(), 1.05 * r * a.cos(), 0.0];
        cord.bar(Coat::Rope, on(a), on(b), 0.012);
    }
    w.round(&cord, 8, 0.0);
    w.bar(Coat::Rope, [0.0, r, 0.0], [0.0, up - 0.03, 0.0], 0.022);
    w.block(TURQUOISE, [0.11, 0.07, 0.11], [0.0, r + 0.02, 0.0]);
    vec![
        lit(
            boss([r; 3], [9, 14], at, glow([1.0, 0.74, 0.44], 1.7)),
            Lamp::Bulb { over: 2.3 },
        ),
        w.part(at, id_quat()),
    ]
}

/// What stands round the walls within.
fn furniture() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (k, e) in [(1, -1.0), (7, 1.0)] {
        let mut set = corner(0.5 * e);
        // By the table, on the side away from the door.
        set.extend(carried(
            armchair(),
            [e * 1.05, 0.0, -2.98],
            quat_y(e * 1.3),
            1.0,
        ));
        parts.extend(side(k, set));
    }
    for k in [2, 6] {
        let high = cloth_at(3.35) - 0.03;
        let mut pair = Vec::new();
        for e in [-1.0, 1.0] {
            pair.extend(carried(
                sling(high),
                [e * 0.78, 0.0, -3.40],
                quat_y(PI + e * 0.22),
                1.0,
            ));
        }
        pair.extend(carried(small_table(), [0.0, 0.0, -3.72], id_quat(), 0.72));
        parts.extend(side(k, pair));
    }
    parts.extend(side(4, hammock()));

    // The boards against one wall, music and the poster at the other.
    let inside = -OUT + THICK;
    let mut rack = Vec::new();
    for (i, (x, long, coats)) in [
        (-0.95, 2.35, [LEMON, WHITE]),
        (-0.28, 2.62, [WHITE, CORAL]),
        (0.39, 2.45, [TURQUOISE, LEMON]),
        (1.06, 2.28, [CORAL, WHITE]),
    ]
    .into_iter()
    .enumerate()
    {
        rack.extend(carried(
            board(long, coats),
            [x, 0.07, inside + 0.26],
            quat_z(0.02 * (i as f32 - 1.5)),
            1.0,
        ));
    }
    for (y, out) in [(0.06, 0.22), (1.55, 0.31)] {
        rack.push(firm(slab(
            [2.75, 0.07, 0.12],
            [0.05, y, inside + out],
            Coat::Paint(Hue::Teak),
        )));
    }
    for x in [-1.28, 1.38] {
        rack.push(slab(
            [0.07, 0.07, 0.36],
            [x, 1.552, inside + 0.17],
            Coat::Paint(Hue::Teak),
        ));
    }
    parts.extend(side(3, rack));
    let mut music = carried(
        gramophone(),
        [0.55, 0.0, inside + 0.36],
        quat_y(PI - 0.15),
        1.0,
    );
    music.push(poster().part([-0.55, 1.80, inside + 0.022], quat_y(PI)));
    music.extend(tub(
        [-1.20, 0.0, inside + 0.42],
        0.24,
        Coat::Bloom,
        [0.36, 0.95],
    ));
    parts.extend(side(5, music));
    parts
}

/// What stands about without: tubs by the door, a bench in the shade, boards
/// and a lifebelt on the back, a palm that leans over it.
fn outside() -> Vec<Generator> {
    let mut front = Vec::new();
    for e in [-1.0, 1.0] {
        front.extend(tub(
            [e * 1.45, 0.0, -OUT - 0.42],
            0.25,
            Coat::Bloom,
            [0.38, 0.80],
        ));
    }
    let mut parts = side(0, front);
    for k in [1, 7] {
        let mut sits = seat([0.0, 0.46, -OUT - 0.40], 3);
        sits.transform.translation.0[2] -= 0.04;
        parts.extend(side(
            k,
            vec![
                bench(2.0).part([0.0, 0.0, -OUT - 0.38], id_quat()),
                firm(slab([1.9, 0.05, 0.40], [0.0, 0.425, -OUT - 0.40], WHITE)),
                sits,
            ],
        ));
    }
    let mut back = Vec::new();
    for (x, long, coats) in [
        (-0.72, 2.25, [CORAL, LEMON]),
        (0.05, 2.45, [Coat::Paint(Hue::Sky), WHITE]),
    ] {
        back.extend(carried(
            board(long, coats),
            [x, 0.01, -OUT - 0.25],
            quat_x(0.045),
            1.0,
        ));
    }
    back.extend(lifebelt([1.02, 1.72, -OUT - 0.10], 0.33, CORAL));
    parts.extend(side(5, back));
    // Two oars crossed on the other wall at the back, floats on a line.
    let mut oars = Icing::new();
    let mut oar = Icing::new();
    oar.rod(WHITE, [0.0, -1.05, 0.0], [0.0, 1.02, 0.0], 0.024, 0.0);
    oar.block(CORAL, [0.17, 0.62, 0.030], [0.0, 0.82, 0.0]);
    oar.block(WHITE, [0.180, 0.12, 0.048], [0.0, 0.74, 0.0]);
    for e in [-1.0, 1.0] {
        oars.set(&oar, [0.0, 1.86, 0.030 * e], quat_z(0.72 * e));
    }
    let mut dry = vec![oars.part([0.0, 0.0, -OUT - 0.08], id_quat())];
    for (x, y, hue) in [
        (-0.42, 1.24, Hue::Lemon),
        (0.0, 1.16, Hue::Coral),
        (0.42, 1.24, Hue::Turquoise),
    ] {
        dry.push(super::drift::float(0.12, hue).part([x, y, -OUT - 0.14], id_quat()));
    }
    parts.extend(side(3, dry));
    parts.extend(tall_palm([-3.9, -0.1, 4.35], 7.4, [-0.55, 0.75]));
    parts
}

/// A palm on `foot`, `high` to its crown, leaning by `lean`: one feather for
/// all of its head, which a house has to be sparing with.
fn tall_palm(foot: [f32; 3], high: f32, lean: [f32; 2]) -> Vec<Generator> {
    let bend = |t: f32| plus(foot, [lean[0] * t * t, high * t, lean[1] * t * t]);
    let trunk: Vec<[f32; 4]> = (0..=5)
        .map(|i| {
            let [x, y, z] = bend(i as f32 / 5.0);
            [x, y, z, [0.21, 0.145, 0.130, 0.125, 0.145, 0.10][i]]
        })
        .collect();
    let mut frond = Icing::new();
    let line = [
        [0.06_f32, 0.02],
        [0.55, 0.34],
        [1.10, 0.36],
        [1.58, 0.06],
        [1.86, -0.44],
    ];
    for (i, pair) in line.windows(2).enumerate() {
        let [[x0, y0], [x1, y1]] = [pair[0], pair[1]];
        let long = (x1 - x0).hypot(y1 - y0);
        let wide = [0.22, 0.36, 0.34, 0.24, 0.04];
        for e in [-1.0, 1.0] {
            let comb: Vec<[f32; 2]> = [
                [0.0, 0.0],
                [1.0, 0.0],
                [1.45, 1.0],
                [0.78, 0.30],
                [1.08, 1.0],
                [0.44, 0.30],
                [0.70, 0.95],
                [0.12, 0.30],
            ]
            .into_iter()
            .map(|[u, v]: [f32; 2]| {
                let far = wide[i] + (wide[i + 1] - wide[i]) * u.min(1.0);
                [u * long, v * far]
            })
            .collect();
            frond.sheet_turned(
                [Coat::Leaf, Coat::LightLeaf][(i + (e > 0.0) as usize) % 2],
                &comb,
                [x0, y0, 0.0],
                basis([x1 - x0, y1 - y0, 0.0], [0.0, -0.62, e]),
            );
        }
    }
    let mut crown = Icing::new();
    for (n, from, hang, size) in [
        (8, 0.0, -0.32, 1.0),
        (7, 0.4, 0.10, 0.98),
        (5, 0.2, 0.52, 0.8),
    ] {
        let mut one = Icing::new();
        one.set(&frond.scaled(size), [0.0; 3], quat_z(hang));
        crown.round(&one, n, from);
    }
    let mut nut = Icing::new();
    nut.stump(
        Coat::Dates,
        [0.17, 0.24, 0.17],
        [0.17, -0.14, 0.0],
        id_quat(),
        0.5,
    );
    crown.round(&nut, 5, 0.2);
    vec![
        limb(&trunk, [9, 3], Coat::Trunk),
        crown.part(bend(1.0), id_quat()),
    ]
}

fn build_tree() -> Generator {
    let deck = Coat::Lying(Hue::Deck, 0.14);
    let floor = firm(drum(
        5.25,
        FLOOR + 0.03,
        GORES as u32,
        [0.0, (FLOOR - 0.03) / 2.0, 0.0],
        deck,
    ));
    let porch = [3.9, 1.35];
    let porch_z = -5.02;
    let mut parts = vec![
        footing_disc(4.95, CLEARANCE),
        footing(porch[0] - 0.2, porch[1] - 0.1, [0.0, porch_z], CLEARANCE),
        firm(slab(
            [porch[0], FLOOR + 0.02, porch[1]],
            [0.0, (FLOOR - 0.044) / 2.0, porch_z],
            deck,
        )),
        // The tiles of the room, eight-sided as it is.
        tipped(
            drum(
                (OUT - THICK + 0.05) / FRAC_PI_8.cos(),
                0.03,
                8,
                [0.0, FLOOR + 0.002, 0.0],
                Coat::Terrace,
            ),
            quat_y(FRAC_PI_8),
        ),
    ];
    parts.extend(carried(
        stoop(FLOOR - 0.012, 2.0, Coat::Stucco(Hue::White)),
        [0.0, 0.0, porch_z - porch[1] / 2.0],
        id_quat(),
        1.0,
    ));
    parts.extend(walls());
    parts.extend(carried(umbrella(), [0.0, FLOOR, 0.0], id_quat(), 1.0));
    parts.extend(entrance());
    parts.extend(sign());
    parts.extend(burning(tank()));
    parts.extend(bar());
    parts.extend(furniture());
    for k in [1.0, 4.0, 7.0] {
        let turn = -FRAC_PI_2 - FRAC_PI_4 * k;
        parts.extend(burning(globe(turn, 3.05, 2.12)));
    }
    parts.extend(outside());
    parts.push(keeper(
        [0.70, FLOOR, -0.72],
        1.0,
        ThemeArchetype::CoastalResort,
        0x5A17,
    ));
    nest(floor, bound(massed(parts)))
}
