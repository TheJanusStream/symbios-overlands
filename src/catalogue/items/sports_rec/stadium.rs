//! The stadium (#972), the set's lit hero: an oval bowl one can walk into.
//! Mown stripes and a red track lie in the middle, six rows of seats in
//! mixed colours climb round them, drifting from blue over green and yellow
//! to orange as one goes round. Over the far half a roof of clear sheets
//! swings from mast to mast, high where a mast holds it and low between,
//! with the sky showing between its panels; from dusk it glows with the
//! light under it, and four flowers of lamps burn over the grass.
//!
//! The bowl is an oval: two half rings round (±[`L`], 0) and the straight
//! stretches between them. A half ring one sees is one cut cylinder; the
//! blocks one stands on are hidden a hair under it, for a ring's collider
//! would close its hole.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, bind, bind_walls, cylinder_tapered, drum, firm, footing, footing_disc, id_quat, limb,
    nest, prim, quat_mul, quat_x, quat_y, slab, strut, torus, with_cut, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp, Generator, GeneratorKind, SovereignMaterialSettings, SovereignTextureConfig};
use crate::seeded_defaults::ThemeArchetype;

use super::bands::{Wave, cords, swell};
use super::cloth::{Canopy, Tent, cable, cusp, hung, mast};
use super::coats::{BANDS, Coat};
use super::figures::Figure;
use super::fx;
use super::kit::{MIXES, SEAT, SEAT_COATS, ball, banner, flower, grammar, net, rooted, set};

pub struct Stadium;

impl CatalogueEntry for Stadium {
    fn slug(&self) -> &'static str {
        "stadium"
    }
    fn name(&self) -> &'static str {
        "Stadium"
    }
    fn description(&self) -> &'static str {
        "Floodlit bowl of seats like confetti round a red track, under clear tent roofs swung from white masts."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SportsRec]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SPORTS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 22.0,
            min_spawn_dist: 60.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half the straight stretch, the ground's level, and the radii of the
/// grass, the track and the bowl's rim.
const L: f32 = 4.6;
const FLOOR: f32 = 0.50;
const GRASS: f32 = 5.45;
const TRACK: f32 = 7.6;
const RIM: f32 = 13.15;
/// The rows: how many, how deep, how high each.
const ROWS: usize = 6;
const TREAD: f32 = 0.86;
const RISE: f32 = 0.43;
/// The rim wall's top.
const WALL: f32 = FLOOR + 3.55;
/// How far what stands off the footing goes down: a bowl is laid where the
/// ground falls away.
const DEEP: f32 = 5.0;
/// Half the way in, cut through the front.
const GATE: f32 = 2.1;

fn row(i: usize) -> (f32, f32) {
    (TRACK + TREAD * i as f32, FLOOR + RISE * (i + 1) as f32)
}

/// A half ring round one end of the oval: `side` +1 is the one toward +X.
fn half_ring(side: f32, [inner, outer]: [f32; 2], [low, high]: [f32; 2], coat: Coat) -> Generator {
    let kind = cylinder_tapered(outer, high - low, 56, 0.0, coat.into());
    // A cut runs from nought to one: the right half is the left one turned.
    let turn = if side > 0.0 { PI } else { 0.0 };
    prim(
        with_cut(kind, [0.25, 0.75], [0.0, 1.0], (inner / outer).min(0.95)),
        [side * L, (low + high) / 2.0, 0.0],
        quat_y(turn),
    )
}

/// A flat oval of `r`, its top at `top`: two half discs and what is between.
fn oval(r: f32, top: f32, deep: f32, coat: Coat) -> Vec<Generator> {
    let mut parts: Vec<Generator> = [-1.0, 1.0]
        .into_iter()
        .map(|side| firm(half_ring(side, [0.0, r], [top - deep, top], coat)))
        .collect();
    parts.push(firm(slab(
        [2.0 * L, deep, 2.0 * r],
        [0.0, top - deep / 2.0, 0.0],
        coat,
    )));
    parts
}

/// A point of the oval of radius `r` at the share `u` of its far half, from
/// the end on the right hand (+X) round the back to the left.
fn far_half(u: f32, r: f32) -> [f32; 2] {
    let arc = FRAC_PI_2 * r;
    let whole = 2.0 * arc + 2.0 * L;
    let s = u * whole;
    if s < arc {
        let a = s / r;
        [L + r * a.cos(), r * a.sin()]
    } else if s < arc + 2.0 * L {
        [L - (s - arc), r]
    } else {
        let a = FRAC_PI_2 + (s - arc - 2.0 * L) / r;
        [-L + r * a.cos(), r * a.sin()]
    }
}

/// The grass, the track, the lines on both, the goals.
fn field(parts: &mut Vec<Generator>, solid: &mut Vec<Generator>) {
    // The track's clay lies on the bowl's floor, the grass a little prouder.
    // Grass and steps go down as deep as a footing, so that they stay
    // level in a town at war.
    solid.extend(oval(GRASS, FLOOR + 0.035, 1.20, Coat::Turf));
    // Where the mower went the other way.
    let stripes: Vec<String> = (0..5)
        .map(|i| format!("~1: M({:.2})", 3.16 * i as f32 - 7.11))
        .collect();
    let rules = format!(
        "Lot --> Size(0.001,0.001,0.001) Split(Z) {{ {} }}\n\
         M(x) --> Translate(x,{:.3},-4.25) Size(1.58,1.2,8.5) Mat(\"M\") I(\"Mown\")",
        stripes.join(" | "),
        FLOOR - 1.151,
    );
    solid.push(rooted(grammar(rules, &[("M", Coat::Mown)], &[])));
    let top = FLOOR + 0.052;
    let mut chalk = |size: [f32; 2], at: [f32; 2]| {
        // What runs away from one lies on what runs across.
        let up = if size[0] < size[1] { 0.003 } else { 0.0 };
        parts.push(slab(
            [size[0], 0.018, size[1]],
            [at[0], top + up, at[1]],
            Coat::Chalk,
        ));
    };
    for z in [-4.2, 4.2] {
        chalk([15.8, 0.09], [0.0, z]);
    }
    chalk([0.09, 8.4], [0.0, 0.0]);
    for side in [-1.0, 1.0] {
        chalk([0.09, 8.49], [side * 7.9, 0.0]);
        chalk([0.09, 4.6], [side * 5.7, 0.0]);
        for z in [-2.3, 2.3] {
            chalk([2.2, 0.09], [side * 6.8, z]);
        }
    }
    parts.push(prim(
        torus(0.045, 1.35, Coat::Chalk.into()),
        [0.0, top - 0.032, 0.0],
        id_quat(),
    ));
    // Lanes: two chalk lines right round.
    for r in [6.15, 6.88] {
        for side in [-1.0, 1.0] {
            let kind = with_cut(
                torus(0.03, r, Coat::Chalk.into()),
                [0.25, 0.75],
                [0.0, 1.0],
                0.0,
            );
            let turn = if side > 0.0 { PI } else { 0.0 };
            parts.push(prim(kind, [side * L, FLOOR - 0.012, 0.0], quat_y(turn)));
            parts.push(slab(
                [2.0 * L, 0.03, 0.06],
                [0.0, FLOOR + 0.003, side * r],
                Coat::Chalk,
            ));
        }
    }
    // The finish, chequered, on the far straight.
    for i in 0..6 {
        let z = GRASS + 0.18 + 0.33 * i as f32;
        for k in 0..2 {
            if (i + k) % 2 == 0 {
                parts.push(slab(
                    [0.24, 0.02, 0.33],
                    [3.0 + 0.24 * k as f32, FLOOR + 0.016, z],
                    Coat::Chalk,
                ));
            }
        }
    }
    for side in [-1.0_f32, 1.0] {
        let (x, wide, high) = (side * 7.9, 1.2, 1.25);
        let y = FLOOR + 0.03;
        for z in [-wide, wide] {
            parts.push(strut(
                [x, y, z],
                [x, y + high, z],
                0.045,
                10,
                Coat::White.into(),
            ));
            let back = [x + side * 0.72, y + 0.01, z];
            parts.push(strut([x, y + high, z], back, 0.022, 6, Coat::White.into()));
        }
        parts.push(strut(
            [x, y + high, -wide],
            [x, y + high, wide],
            0.045,
            10,
            Coat::White.into(),
        ));
        let long = high.hypot(0.72);
        let sheet = net([2.0 * wide, long], 0.16, 0.012, Coat::Chalk);
        // It leans from the bar down and back.
        let turn = quat_mul(quat_y(side * FRAC_PI_2), quat_x(-(0.72_f32).atan2(high)));
        parts.push(set(sheet, [x + side * 0.72, y, 0.0], turn));
    }
    parts.extend(ball(
        [0.35, FLOOR + 0.19, -0.2],
        0.15,
        &[Coat::White, Coat::Deep],
    ));
    // Hurdles on the near side, one lane each.
    for (i, coat) in [Coat::Yellow, Coat::Sky, Coat::Orange]
        .into_iter()
        .enumerate()
    {
        let (x, z) = (-3.9 + 0.55 * i as f32, -(5.82 + 0.70 * i as f32));
        for dz in [-0.24, 0.24] {
            parts.push(slab(
                [0.03, 0.62, 0.03],
                [x, FLOOR + 0.30, z + dz],
                Coat::White,
            ));
            parts.push(slab(
                [0.36, 0.034, 0.042],
                [x - 0.15, FLOOR + 0.014, z + dz],
                Coat::White,
            ));
        }
        parts.push(slab(
            [0.035, 0.12, 0.60],
            [x - 0.004, FLOOR + 0.60, z],
            coat,
        ));
    }
}

/// The seats' steps: the rings one sees, and the blocks under them.
fn stands(parts: &mut Vec<Generator>, solid: &mut Vec<Generator>) {
    for i in 0..ROWS {
        let (r, y) = row(i);
        let outer = r + TREAD + 0.05;
        let low = y - RISE - 0.08;
        // The straight steps lie a hair lower, for the rings reach into them.
        let flat = y - 0.0025;
        for side in [-1.0, 1.0] {
            // No two of them end at one depth, nor are cut in one plane.
            let under = [-0.70 - 0.02 * i as f32, y];
            let mut ring = half_ring(side, [r, outer.min(12.7)], under, Coat::White);
            ring.transform.translation.0[0] -= side * 0.003 * i as f32;
            parts.push(ring);
            // The front stretch, either side of the way in, and the back.
            let long = L - GATE - 0.1;
            solid.push(firm(slab(
                [long, flat - low, TREAD + 0.05],
                [
                    side * (GATE + 0.1 + long / 2.0),
                    (flat + low) / 2.0,
                    -(r + outer) / 2.0,
                ],
                Coat::White,
            )));
        }
        solid.push(firm(slab(
            [2.0 * L, flat - low, TREAD + 0.05],
            [0.0, (flat + low) / 2.0, (r + outer) / 2.0],
            Coat::White,
        )));
    }
    // Under the last row and out to the rim stands the wall.
    for side in [-1.0, 1.0] {
        parts.push(half_ring(
            side,
            [RIM * 0.952, RIM],
            [-0.70, WALL],
            Coat::Render,
        ));
        parts.push(half_ring(
            side,
            [(RIM + 0.10) * 0.95, RIM + 0.10],
            [WALL, WALL + 0.12],
            Coat::Sky,
        ));
        let long = L - GATE;
        let z = -(RIM - 0.3);
        solid.push(firm(slab(
            [long, WALL + 0.7, 0.6],
            [side * (GATE + long / 2.0), (WALL - 0.7) / 2.0, z],
            Coat::Render,
        )));
        parts.push(slab(
            [long, 0.12, 0.72],
            [side * (GATE + long / 2.0), WALL + 0.06, z],
            Coat::Sky,
        ));
        // The way in has walls of its own, that rise with the rows.
        for i in 0..ROWS {
            let (r, y) = row(i);
            solid.push(firm(slab(
                [
                    0.24 + 0.006 * (i % 2) as f32,
                    y + 0.10,
                    TREAD + 0.002 * i as f32,
                ],
                [side * (GATE - 0.02), (y + 0.10) / 2.0, -(r + TREAD / 2.0)],
                if i % 2 == 0 { Coat::Sky } else { Coat::White },
            )));
        }
    }
    solid.push(firm(slab(
        [2.0 * L, WALL + 0.7, 0.6],
        [0.0, (WALL - 0.7) / 2.0, RIM - 0.3],
        Coat::Render,
    )));
    parts.push(slab(
        [2.0 * L, 0.12, 0.72],
        [0.0, WALL + 0.06, RIM - 0.3],
        Coat::Sky,
    ));
}

/// What one stands on in the two half rings: under each row a ring of
/// blocks, and one behind the wall's face. They are hidden; what shows are
/// round windows in the wall, two to a block, lit from dusk.
fn blocks() -> Generator {
    const CHORDS: usize = 7;
    let half = PI / CHORDS as f32 / 2.0;
    let mut calls = Vec::new();
    for side in [1.0_f32, -1.0] {
        for k in 0..CHORDS {
            let a = -FRAC_PI_2 + half * (2 * k + 1) as f32;
            let turn = side * (FRAC_PI_2 - a) / 2.0;
            // Neighbours lie at two heights, for they meet.
            let down = 0.004 * (k % 2) as f32;
            calls.push(format!(
                "~1: W({},{:.5},{:.5},{down})",
                side * L,
                turn.cos(),
                turn.sin()
            ));
        }
    }
    let mut blocks: Vec<String> = (0..ROWS)
        .map(|i| {
            let (r, y) = row(i);
            let long = 2.0 * (r + 0.13) * half.tan();
            format!(
                "~1: B({long:.2},{:.2},{:.2},0.32,{:.2})",
                y - 0.35,
                r + 0.03,
                TREAD - 0.03
            )
        })
        .collect();
    let r = RIM - 0.62;
    let long = 2.0 * (r + 0.05) * half.tan();
    blocks.push(format!(
        "~1: B({long:.2},0.02,{r:.2},{:.2},0.22)",
        WALL - 0.05
    ));
    let aside = (half / 4.0).sin();
    blocks.extend([-1.0, 1.0].map(|side| format!("~1: O({:.5})", side * aside)));
    let disc = |name: &str, r: f32, deep: f32| {
        format!(
            "\n{name} --> Rotate(0.7071,0.7071,0,0) Translate(-{r},0,-{r}) Size({},{deep},{}) Mat(\"{name}\") I(\"Disc\")",
            2.0 * r,
            2.0 * r
        )
    };
    let rules = format!(
        "Lot --> Size(0.001,0.001,0.001) Split(Z) {{ {} }}\n\
         W(x,w,j,d) --> Translate(x,-d,0) Rotate(w,0,j,0) Split(Z) {{ {} }}\n\
         B(l,y,r,h,t) --> Translate(-l/2,y,r) Size(l,h,t) Mat(\"A\") I(\"Wall\")\n\
         O(j) --> Rotate({:.5},0,j,0) Translate(0,1.0,{:.2}) Split(Z) {{ ~1: R | ~1: E }}{}{}",
        calls.join(" | "),
        blocks.join(" | "),
        (half / 4.0).cos(),
        RIM - 0.3,
        disc("R", 0.44, 0.33),
        disc("E", 0.34, 0.35),
    );
    let coats = [("A", Coat::White), ("R", Coat::Yellow), ("E", Coat::Room)];
    let mut part = grammar(rules, &coats, &["Disc"]);
    if let GeneratorKind::Shape { solid_meshes, .. } = &mut part.kind {
        // The names of `util::bind_walls`, whose blocks may stand in the
        // ground.
        *solid_meshes = ["Post", "Wall"].map(String::from).to_vec();
    }
    part
}

/// Every seat, in one grammar: twenty wedges of the bowl, six rows each.
fn seats() -> Generator {
    const WEDGES: usize = 9;
    let half = PI / WEDGES as f32 / 2.0;
    let mut calls = Vec::new();
    // Round from the front's right hand over the right end and the back to
    // the front's left: blue, green, yellow, orange.
    let mut ends = Vec::new();
    for side in [1.0_f32, -1.0] {
        for k in 0..WEDGES {
            let a = -FRAC_PI_2 + half * (2 * k + 1) as f32;
            let turn = side * (FRAC_PI_2 - a) / 2.0;
            let share = (k as f32 + 1.5) / (2.0 * WEDGES as f32 + 4.0);
            let share = if side > 0.0 { share } else { 1.0 - share };
            ends.push((share, side * L, turn));
        }
    }
    let mix = |share: f32, k: usize| {
        let at = share * 4.0 + if k.is_multiple_of(2) { -0.22 } else { 0.22 };
        (at.max(0.0) as usize).min(3)
    };
    for (k, (share, x, turn)) in ends.into_iter().enumerate() {
        calls.push(format!(
            "~1: W{}({x},{:.5},{:.5})",
            mix(share, k),
            turn.cos(),
            turn.sin()
        ));
    }
    for (k, x) in [L / 2.0, -L / 2.0].into_iter().enumerate() {
        calls.push(format!("~1: S{}({x},1,0,4.3)", 1 + k));
    }
    for (mix, x) in [(0, 3.4), (3, -3.4)] {
        calls.push(format!("~1: S{mix}({x},0,1,2.1)"));
    }
    let mut rules = format!(
        "Lot --> Size(0.001,0.001,0.001) Split(Z) {{ {} }}\n{SEAT}",
        calls.join(" | ")
    );
    let place = "Translate(x,-0.01,0) Rotate(w,0,j,0)";
    for (i, mix) in MIXES.iter().enumerate() {
        let mut bent = Vec::new();
        let mut straight = Vec::new();
        for k in 0..ROWS {
            let (r, y) = row(k);
            let long = 2.0 * (r + 0.3) * half.tan() - 0.42;
            bent.push(format!("~1: R{i}({:.2},{y:.2},{long:.2})", r + 0.34));
            straight.push(format!("~1: R{i}({:.2},{y:.2},l)", r + 0.34));
        }
        rules.push_str(&format!(
            "\nW{i}(x,w,j) --> {place} Split(Z) {{ {} }}\n\
             S{i}(x,w,j,l) --> {place} T{i}(l)\n\
             T{i}(l) --> Split(Z) {{ {} }}\n\
             R{i}(r,y,l) --> Translate(-l/2,y,r) Size(l,0.62,0.44) Repeat(X,0.48) {{ Pick{i} }}\n\
             Pick{i} --> {mix}",
            bent.join(" | "),
            straight.join(" | "),
        ));
    }
    grammar(rules, &SEAT_COATS, &[])
}

/// The painted point on a mast's tip.
fn finial([x, y, z]: [f32; 3], r: f32, coat: Coat) -> Generator {
    limb(
        &[[x, y - 0.6 * r, z, r], [x, y + 2.6 * r, z, 0.012]],
        [10, 2],
        coat,
    )
}

/// The roof over the far half, its masts, its cables.
fn roof(parts: &mut Vec<Generator>, trim: &mut Vec<Generator>, solid: &mut Vec<Generator>) {
    const BAYS: usize = 5;
    let rear = |u: f32| {
        let [x, z] = far_half(u, 14.0);
        [x, 5.35 + 1.15 * cusp(u, BAYS), z]
    };
    let front = |u: f32| {
        let [x, z] = far_half(u, 8.3 - 0.5 * cusp(u, BAYS));
        [x, 6.35 + 2.35 * cusp(u, BAYS), z]
    };
    let sheets = Canopy {
        strips: 25,
        gap: 0.085,
        sag: 0.62,
        thick: 0.035,
    };
    parts.extend(sheets.cloth(rear, front, |i| match i % 5 {
        2 => BANDS[(i / 5) % 4].cloth(),
        1 | 3 => Coat::Acrylic,
        _ => Coat::Ice,
    }));
    parts.extend(sheets.edge(front, BAYS, 0.07));
    // The back edge is held to the wall, and a cable lies along the middle
    // and ties the strips together: both run straight from strip to strip.
    let over = |u: f32| {
        let [x, y, z] = hung(rear(u), front(u), sheets.sag, 0.52);
        [x, y + 0.03, z]
    };
    for i in 0..sheets.strips {
        let [a, b] = [i, i + 1].map(|k| k as f32 / sheets.strips as f32);
        trim.push(strut(rear(a), rear(b), 0.055, 8, Coat::White.into()));
        trim.push(cable(over(a), over(b), 0.024));
    }
    for i in 0..=BAYS {
        let u = i as f32 / BAYS as f32;
        let [x, z] = far_half(u, 14.35);
        let [tx, tz] = far_half(u, 15.1);
        let [ax, az] = far_half(u, 16.6);
        let tip = [tx, 12.9, tz];
        parts.push(mast([x, 0.0, z], tip, 0.24, Coat::White));
        solid.push(firm(drum(
            0.24,
            DEEP + 2.3,
            14,
            [x, 1.15 - DEEP / 2.0, z],
            Coat::White,
        )));
        trim.push(finial([tx, 12.92, tz], 0.17, BANDS[i % 4]));
        let below = [tx, 12.55, tz];
        trim.push(cable(below, front(u), 0.032));
        trim.push(cable(below, rear(u), 0.028));
        trim.push(cable(
            below,
            hung(rear(u), front(u), sheets.sag, 0.5),
            0.024,
        ));
        trim.push(cable(below, [ax, 0.05, az], 0.030));
        solid.push(firm(drum(
            0.30,
            DEEP + 0.45,
            12,
            [ax, 0.225 - DEEP / 2.0, az],
            Coat::White,
        )));
        // Fans of thin cable down to the front edge at either hand.
        for du in [-0.055, 0.055] {
            let v = u + du;
            if (0.0..=1.0).contains(&v) {
                trim.push(cable(below, front(v), 0.018));
            }
        }
        let [rx, ry, rz] = rear(u);
        trim.push(strut(
            [rx, ry, rz],
            [x, ry - 0.1, z],
            0.06,
            8,
            Coat::White.into(),
        ));
    }
}

/// Four flowers of lamps: two on masts of the roof, two on masts at the
/// front, each over its own quarter of the grass.
fn lamps(parts: &mut Vec<Generator>, trim: &mut Vec<Generator>, solid: &mut Vec<Generator>) {
    let front = |side: f32| {
        let a = 0.98_f32;
        [side * (L + 14.1 * a.cos()), -14.1 * a.sin()]
    };
    let [bx, bz] = far_half(0.2, 14.55);
    for (i, [x, z]) in [front(1.0), front(-1.0), [bx, bz], [-bx, bz]]
        .into_iter()
        .enumerate()
    {
        let near = i < 2;
        let y = if near { 11.4 } else { 11.0 };
        if near {
            parts.push(mast([x, 0.0, z], [x, 12.3, z], 0.22, Coat::White));
            solid.push(firm(drum(
                0.24,
                DEEP + 2.3,
                14,
                [x, 1.15 - DEEP / 2.0, z],
                Coat::White,
            )));
            trim.push(finial([x, 12.34, z], 0.15, Coat::Yellow));
        }
        let pool = [x.signum() * 4.6, FLOOR, z.signum() * 2.4];
        let aim = [pool[0] - x, pool[1] - y, pool[2] - z];
        let flat = aim[0].hypot(aim[2]);
        let yaw = (-aim[0]).atan2(-aim[2]);
        let out = [aim[0] / flat, aim[2] / flat];
        let at = [x + 0.48 * out[0], y, z + 0.48 * out[1]];
        let light = Lamp::Flood { over: y, aim };
        let turn = quat_mul(quat_y(yaw), quat_x(-0.62));
        parts.extend(flower(1.25, at, turn, Some(light)));
        trim.push(strut(
            [x, y - 0.5, z],
            [at[0], y, at[2]],
            0.05,
            8,
            Coat::White.into(),
        ));
        trim.push(strut(
            [x, y + 0.6, z],
            [at[0], y, at[2]],
            0.04,
            8,
            Coat::White.into(),
        ));
    }
}

/// What meets a visitor: the board over the way in, its two masts, the Wave
/// round the wall, banners, two striped stalls.
fn entrance(parts: &mut Vec<Generator>, trim: &mut Vec<Generator>, solid: &mut Vec<Generator>) {
    // The Wave runs round either end of the bowl as four ropes.
    for side in [-1.0, 1.0] {
        parts.push(rooted(cords(
            |t| {
                let a = -FRAC_PI_2 + PI * t;
                let r = RIM + 0.09;
                [
                    side * (L + r * a.cos()),
                    2.55 + 0.42 * swell(1.5 * t),
                    r * a.sin(),
                ]
            },
            30,
            0.15,
            BANDS,
        )));
        // Raking ribs stand against the wall under it.
        for k in 0..8 {
            let a = -FRAC_PI_2 + PI * (k as f32 + 0.5) / 8.0;
            let at = |r: f32| [side * (L + r * a.cos()), r * a.sin()];
            // They go on down into falling ground on the same slant.
            let ([x0, z0], [x1, z1]) = (at(RIM + 1.65), at(RIM + 0.02));
            trim.push(limb(
                &[[x0, -3.0, z0, 0.115], [x1, WALL - 0.05, z1, 0.07]],
                [8, 2],
                Coat::White,
            ));
        }
        trim.extend(
            Wave {
                at: [side * (GATE + 1.28), 2.55, -RIM - 0.02],
                long: 2.4,
                band: 0.285,
                rise: 0.0,
                yaw: 0.0,
            }
            .boards(0.10, BANDS),
        );
    }
    trim.extend(
        Wave {
            at: [0.0, 2.55, RIM + 0.02],
            long: 2.0 * L,
            band: 0.285,
            rise: 0.42,
            yaw: PI,
        }
        .boards(0.12, BANDS),
    );
    // The board that bridges the way in.
    let z = -(RIM - 0.45);
    for side in [-1.0, 1.0] {
        let x = side * (GATE + 0.62);
        parts.push(mast([x, 0.1, z], [x, 9.3, z], 0.17, Coat::White));
        solid.push(firm(drum(0.17, 3.4, 14, [x, WALL + 1.0, z], Coat::White)));
        trim.push(finial([x, 9.33, z], 0.12, Coat::Orange));
        trim.push(cable([x, 9.1, z], [side * 0.4, 7.72, z], 0.02));
    }
    trim.push(firm(slab([5.2, 2.3, 0.34], [0.0, 6.55, z], Coat::Night)));
    for y in [5.36, 7.74] {
        trim.push(slab([5.66, 0.14, 0.44], [0.0, y, z], Coat::White));
    }
    // Outside, three players over the Wave.
    for (i, figure) in [Figure::Runner, Figure::Jumper, Figure::Kicker]
        .into_iter()
        .enumerate()
    {
        trim.push(figure.drawn(
            [1.65 - 1.65 * i as f32, 5.98, z - 0.176],
            id_quat(),
            1.42,
            [Coat::White, [Coat::Orange, Coat::Yellow, Coat::Orange][i]],
        ));
    }
    trim.extend(
        Wave {
            at: [0.0, 5.70, z - 0.17],
            long: 5.1,
            band: 0.085,
            rise: 0.07,
            yaw: 0.0,
        }
        .boards(0.06, BANDS),
    );
    // Inside, the count in lamps beside a runner of light.
    let mut runner = Figure::Runner.drawn(
        [1.45, 5.66, z + 0.176],
        quat_y(PI),
        1.70,
        [Coat::Dot, Coat::Dot],
    );
    runner.audio = fx::tannoy_hum();
    parts.push(runner);
    parts.push(count([-0.85, 6.55, z + 0.18]));

    // The floor of the way in, and a step before it.
    trim.push(firm(worn(
        [2.0 * GATE - 0.1, 0.5, 5.9],
        0.05,
        [0.0, FLOOR - 0.262, -10.4],
        Coat::Paving,
    )));
    trim.push(firm(worn(
        [7.8, 0.75, 1.9],
        0.06,
        [0.0, -0.125, -14.2],
        Coat::Paving,
    )));
    for side in [-1.0_f32, 1.0] {
        let coats = if side > 0.0 {
            [Coat::Sky, Coat::White, Coat::Leaf]
        } else {
            [Coat::Yellow, Coat::White, Coat::Orange]
        };
        parts.extend(banner([side * 3.45, 0.1, -14.55], 7.2, [0.95, 3.2], &coats));
        // A stall under a pointed tent.
        let [x, sz] = [side * 6.4, -15.35];
        let tent = Tent {
            top: [x, 4.0, sz],
            neck: 0.09,
            eave: [1.75, 2.35],
            gores: 8,
            sag: 0.24,
        };
        let coat = if side > 0.0 { Coat::Yellow } else { Coat::Leaf };
        parts.extend(tent.cloth(&[coat.cloth(), Coat::Acrylic]));
        trim.extend(tent.rim(0.03, Coat::White));
        parts.push(mast([x, 0.0, sz], [x, 4.7, sz], 0.07, Coat::White));
        trim.push(finial([x, 4.72, sz], 0.10, Coat::Orange));
        trim.push(drum(0.13, 0.14, 12, [x, 3.99, sz], coat));
        solid.push(firm(drum(
            0.95,
            DEEP + 1.05,
            20,
            [x, 0.525 - DEEP / 2.0, sz],
            Coat::White,
        )));
        trim.push(drum(1.06, 0.07, 20, [x, 1.08, sz], Coat::Ash));
        for (k, coat) in BANDS.into_iter().enumerate() {
            trim.push(drum(
                0.965 + 0.003 * k as f32,
                0.12,
                20,
                [x, 0.86 - 0.12 * k as f32, sz],
                coat,
            ));
        }
    }
}

/// Two rows of round lamps, five to a side.
fn count(at: [f32; 3]) -> Generator {
    let rim: Vec<String> = (0..20)
        .map(|i| {
            let a = TAU * i as f32 / 20.0;
            format!("({:.3},{:.3})", 0.5 + 0.5 * a.cos(), 0.5 + 0.5 * a.sin())
        })
        .collect();
    let mut calls = Vec::new();
    for (row, won, slot) in [(0.42, 3, "A"), (-0.42, 2, "B")] {
        for i in 0..5 {
            let slot = if i < won { slot } else { "C" };
            calls.push(format!("~1: {slot}({:.2},{row})", -0.96 + 0.48 * i as f32));
        }
    }
    let lamp = |slot: &str| {
        format!(
            "\n{slot}(x,y) --> Translate(x-0.19,y-0.19,0) Size(0.38,0.38,0.001) Mat(\"{slot}\") Lamp"
        )
    };
    let part = grammar(
        format!(
            "Lot --> Size(0.001,0.001,0.001) Split(Z) {{ {} }}\nLamp --> Polygon({}) I(\"Sheet\"){}{}{}",
            calls.join(" | "),
            rim.join(","),
            lamp("A"),
            lamp("B"),
            lamp("C"),
        ),
        &[("A", Coat::Dot), ("B", Coat::Flood), ("C", Coat::Deep)],
        &[],
    );
    set(part, at, id_quat())
}

/// How much of the floodlights lies on the field from dusk, by coat, and on
/// the seats. The four real lights reach the middle of the grass; what they
/// would light besides keeps a faint light of its own, so that the bowl is
/// the bright place of the night.
const FIELD_LIT: [(Coat, f32); 4] = [
    (Coat::Turf, 0.50),
    (Coat::Mown, 0.50),
    (Coat::Clay, 0.32),
    (Coat::Chalk, 0.45),
];
const SEATS_LIT: f32 = 0.30;

/// Lays that light on every part of `tree` that wears one of `coats`.
fn floodlit(tree: &mut Generator, coats: &[(Coat, f32)]) {
    let light = |finish: &mut SovereignMaterialSettings| {
        let worn = |(coat, _): &&(Coat, f32)| SovereignMaterialSettings::from(*coat) == *finish;
        let Some((_, lit)) = coats.iter().find(worn) else {
            return;
        };
        finish.emission_color = match &finish.texture {
            SovereignTextureConfig::Gravel(grit) => grit.color_stone,
            _ => finish.base_color,
        };
        finish.emission_strength = Fp(*lit);
        finish.dusk_to_dawn = true;
    };
    if let GeneratorKind::Shape { materials, .. } = &mut tree.kind {
        materials.values_mut().for_each(light);
    } else if let Some(finish) = tree.kind.material_mut() {
        light(finish);
    }
    for child in &mut tree.children {
        floodlit(child, coats);
    }
}

fn build_tree() -> Generator {
    let (mut solid, mut trim, mut parts) = (Vec::new(), Vec::new(), Vec::new());
    // The bowl's floor, a red oval under everything, as deep as a footing:
    // an end of it knocked askew would lie over the grass.
    let mut floor = oval(TRACK + 0.3, FLOOR, 1.13, Coat::Clay);
    let root = floor.pop().expect("an oval has a middle");
    parts.extend(floor);
    let mut lines = Vec::new();
    field(&mut lines, &mut parts);
    parts.extend(bind(lines).into_iter().map(rooted));
    stands(&mut parts, &mut solid);
    let mut chairs = seats();
    floodlit(&mut chairs, &SEAT_COATS.map(|(_, coat)| (coat, SEATS_LIT)));
    parts.extend([blocks(), chairs].map(rooted));
    roof(&mut parts, &mut trim, &mut solid);
    lamps(&mut parts, &mut trim, &mut solid);
    entrance(&mut parts, &mut trim, &mut solid);
    parts.extend(bind_walls(solid));
    parts.extend(bind(trim));
    let mut root = nest(root, parts);
    floodlit(&mut root, &FIELD_LIT);
    // Signature life: the crowd's murmur in the stands, dust over the pitch.
    root.audio = fx::crowd_murmur();
    attach(
        &mut root,
        fx::field_dust([0.0, FLOOR + 0.8, 0.0], 0x05F0_5A11),
    );
    for (side, sunk) in [(-1.0, 0.0), (1.0, 0.012)] {
        let mut plinth = footing_disc(RIM - 0.35, 22.0);
        plinth.transform.translation.0[0] += side * L;
        plinth.transform.translation.0[1] -= sunk;
        attach(&mut root, plinth);
    }
    let mut porch = footing(7.2, 4.4, [0.0, -12.7], 22.0);
    porch.transform.translation.0[1] -= 0.03;
    attach(&mut root, porch);
    root
}
