//! Aqueduct - an AncientClassical leader for a valley floor. Two tiers of
//! round arches of honey-coloured stone stride across the flat, their
//! voussoirs red and cream by turns, blue and gold roundels between them, a
//! gold key along the top; the open channel runs over their crown. At the
//! +X end it falls into the castellum, a painted water house: a nymph pours
//! over a basin on its -Z front, a bronze dome over her. Cypresses stand
//! along the foot, and someone has strung a washing line under an arch.
//!
//! The long axis runs along X and the arches open through Z, so both long
//! faces show the arcade; the castellum's basin faces -Z.
//!
//! Arches are not cut from a wall - the primitive family has no booleans -
//! so each bay is a ring of voussoirs standing a few centimetres proud of a
//! wall built round it: piers rising past the springing, a haunch block
//! between the rings, and a continuous band above. See [`arcade`] for the
//! rule that keeps those blocks out of the openings.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    attach, boss, carried, cuboid_tapered, drum, firm, footing, foundation_block, hoop, id_quat,
    limb, nest, plus, prim, quat_y, slab, solid, thrown, turning, turns, windblown, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::figures::{Goddess, Holds};
use super::garden::{Amphora, cypress, dove, ivy, poppies, wreath};
use super::house::{RIGHT, door, window};
use super::order::{Entablature, arch};
use super::relief::{Band, Relief};
use crate::catalogue::items::util::bind_walls;

pub struct Aqueduct;

/// Spacing circle the settlement keeps round the aqueduct: half its length.
const CLEARANCE: f32 = 21.5;
/// Centre-to-centre spacing of the piers, both tiers.
const BAY: f32 = 5.0;
/// Bays in the arcade.
const BAYS: usize = 7;
/// Centre of the first (-X) pier.
const X0: f32 = -20.60;
/// Depth (Z) of the lower and the upper tier's arch rings.
const DEPTH_LO: f32 = 3.0;
const DEPTH_HI: f32 = 2.5;
/// How far a voussoir ring stands proud of the wall built round it.
const RING_PROUD: f32 = 0.04;
/// The side of the castellum, the tower the water ends in.
const CAST_W: f32 = 5.5;

impl CatalogueEntry for Aqueduct {
    fn slug(&self) -> &'static str {
        "aqueduct"
    }
    fn name(&self) -> &'static str {
        "Aqueduct"
    }
    fn description(&self) -> &'static str {
        "Two tiers of painted arches carry a channel to a domed water house, where a nymph pours into a basin."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1796).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AncientClassical]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::ANCIENT_BAND
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::ValleyFloor
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 45.0,
        }
    }
    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// x of the castellum's centre: it abuts the last pier's outer face.
fn castellum_x() -> f32 {
    X0 + BAYS as f32 * BAY + PIER_LO * 0.5 + CAST_W * 0.5
}

/// Lower and upper pier widths (X).
const PIER_LO: f32 = 1.7;
const PIER_HI: f32 = 1.5;

/// One tier of the arcade: a pier for each bay end with its haunch blocks
/// on it, a voussoir ring for each bay, and the band across the top. `base` is the floor the piers stand on, `spring` the
/// springing line, `top` the band's top; `ring_t` the ring's thickness.
///
/// Every block between two rings is kept inside the ring's annulus at the
/// heights it spans, so its corners hide behind the proud ring and none of
/// it reaches into an opening. For a block from `h0` to `h1` above the
/// springing that holds when `h1^2 - h0^2 <= Ro^2 - Ri^2`, which is the step
/// the blocks climb by.
#[allow(clippy::too_many_arguments)]
fn arcade(
    pier_w: f32,
    ring_t: f32,
    depth: f32,
    base: f32,
    spring: f32,
    top: f32,
    band_end: f32,
    stones: usize,
) -> Vec<Generator> {
    let wall = depth - 2.0 * RING_PROUD;
    let ri = (BAY - pier_w) * 0.5;
    let ro = ri + ring_t;
    let step2 = (ro * ro - ri * ri) * 0.95;
    // Heights (above the springing) the blocks climb by, up to the crown.
    let mut hs = vec![0.0_f32];
    while *hs.last().expect("starts at zero") < ri {
        let h = *hs.last().expect("non-empty");
        hs.push((h * h + step2).sqrt());
    }
    let band_from = spring + *hs.last().expect("non-empty");
    let half = BAY * 0.5;
    let x_ext = |h: f32| half - (ro * ro - h * h).max(0.0).sqrt();
    let x_int = |h: f32| half - (ri * ri - h * h).max(0.0).sqrt();

    let mut parts = Vec::new();
    for i in 0..=BAYS {
        let x = X0 + i as f32 * BAY;
        let pier_top = spring + hs[1];
        // The last pier runs on into the castellum's wall, as the band does.
        let (x_lo, x_hi) = if i == BAYS {
            (x - pier_w * 0.5, band_end)
        } else {
            (x - pier_w * 0.5, x + pier_w * 0.5)
        };
        parts.push(prim(
            solid(cuboid_tapered(
                [x_hi - x_lo, pier_top - base, wall],
                0.0,
                Coat::Stone.into(),
            )),
            [(x_lo + x_hi) * 0.5, (base + pier_top) * 0.5, 0.0],
            id_quat(),
        ));
        // An end pier carries its haunches on its inner side only; its outer
        // side is the pier's own face, up to the band.
        for w in hs.windows(2).skip(1) {
            let (h0, h1) = (w[0], w[1]);
            let hx = (x_ext(h1) + 0.02).min(x_int(h0) - 0.005);
            let (lo, hi) = match i {
                0 => (x_lo, x + hx),
                _ if i == BAYS => (x - hx, x_hi),
                _ => (x - hx, x + hx),
            };
            parts.push(prim(
                solid(cuboid_tapered(
                    [hi - lo, h1 - h0, wall],
                    0.0,
                    Coat::Stone.into(),
                )),
                [(lo + hi) * 0.5, spring + (h0 + h1) * 0.5, 0.0],
                id_quat(),
            ));
        }
    }
    for b in 0..BAYS {
        let x = X0 + (b as f32 + 0.5) * BAY;
        parts.push(arch(
            ri - 0.015,
            [ring_t + 0.015, depth],
            stones,
            Coat::Red,
            [x, spring, 0.0],
            0.0,
        ));
    }
    // A moulding where the rings spring from the piers.
    let mut impost = Relief::new(1.0);
    for (y, high, out, coat) in [
        (-0.10, 0.20, 0.09, Coat::Cream),
        (-0.23, 0.07, 0.05, Coat::Red),
    ] {
        impost = impost.bar(
            coat,
            [0.0, y, 0.0],
            [pier_w + 2.0 * out, high, depth + 2.0 * out],
            0.0,
        );
    }
    let last = if band_end > 0.0 { BAYS } else { BAYS + 1 };
    let feet: Vec<[f32; 3]> = (0..last)
        .map(|i| [X0 + i as f32 * BAY, spring, 0.0])
        .collect();
    parts.push(impost.each(&feet, id_quat()));
    // Roundels between the rings, on both faces.
    let boss = Relief::new(ring_t * 0.92)
        .oval(Coat::Cream, [0.0; 3], [1.0, 1.0], 0.10 / ring_t, 0.0)
        .oval(Coat::Blue, [0.0; 3], [0.84, 0.84], 0.16 / ring_t, 0.0)
        .oval(Coat::Gold, [0.0; 3], [0.36, 0.36], 0.24 / ring_t, 0.0)
        .oval(Coat::Gold, [0.0; 3], [0.12, 0.70], 0.20 / ring_t, 0.0)
        .oval(Coat::Gold, [0.0; 3], [0.12, 0.70], 0.20 / ring_t, FRAC_PI_2);
    for e in [-1.0, 1.0] {
        let spots: Vec<[f32; 3]> = feet
            .iter()
            .map(|foot| plus(*foot, [0.0, ri * 0.98, e * wall / 2.0]))
            .collect();
        parts.push(boss.each(&spots, id_quat()));
    }
    // The band over the crowns, from the first pier's outer face to
    // `band_end`.
    let x_lo = X0 - pier_w * 0.5;
    parts.push(prim(
        solid(cuboid_tapered(
            [band_end - x_lo, top - band_from, wall],
            0.0,
            Coat::Stone.into(),
        )),
        [(x_lo + band_end) * 0.5, (band_from + top) * 0.5, 0.0],
        id_quat(),
    ));
    parts
}

/// A projecting cornice course along the arcade, its top `rise` above the
/// band it caps so the two tops never share a plane.
fn cornice(top: f32, depth: f32, band_end: f32, pier_w: f32) -> Generator {
    let x_lo = X0 - pier_w * 0.5 - 0.12;
    let h = 0.36;
    let rise = 0.05;
    prim(
        solid(cuboid_tapered(
            [band_end - x_lo, h, depth + 0.24],
            0.0,
            Coat::Marble.into(),
        )),
        [(x_lo + band_end) * 0.5, top + rise - h * 0.5, 0.0],
        id_quat(),
    )
}

fn build_tree() -> Generator {
    let cx = castellum_x();
    // Bands and cornices run 0.2 m into the castellum's wall.
    let into_cast = cx - CAST_W * 0.5 + 0.2;

    // ── Lower tier ──
    let spring_lo = 5.0;
    let top_lo = 7.7;
    let mut lower = arcade(
        PIER_LO, 0.6, DEPTH_LO, 0.0, spring_lo, top_lo, into_cast, 17,
    );
    let cornice_lo = cornice(top_lo, DEPTH_LO, into_cast, PIER_LO);
    let floor_hi = top_lo + 0.05;

    // ── Upper tier ──
    let spring_hi = floor_hi + 2.2;
    let top_hi = spring_hi + 1.75 + 0.5 + 0.35;
    let upper = arcade(
        PIER_HI, 0.5, DEPTH_HI, floor_hi, spring_hi, top_hi, into_cast, 15,
    );
    let floor_ch = top_hi + 0.05;

    // ── The specus: two channel walls with coping, the water between ──
    let ch_len = into_cast - (X0 - PIER_HI * 0.5 - 0.12);
    let ch_x = (into_cast + X0 - PIER_HI * 0.5 - 0.12) * 0.5;
    let wall_h = 1.1;
    let mut channel = vec![];
    for sz in [-1.0_f32, 1.0] {
        let wall = prim(
            solid(cuboid_tapered(
                [ch_len, wall_h, 0.45],
                0.0,
                Coat::Stone.into(),
            )),
            [ch_x, floor_ch + wall_h * 0.5, sz * 0.725],
            id_quat(),
        );
        let coping = prim(
            solid(cuboid_tapered(
                [ch_len + 0.1, 0.16, 0.62],
                0.0,
                Coat::Marble.into(),
            )),
            [ch_x - 0.05, floor_ch + wall_h + 0.08, sz * 0.725],
            id_quat(),
        );
        channel.extend([wall, coping]);
    }
    // The channel's -X end is walled across; the water runs from it into
    // the castellum.
    let ch_lo = ch_x - ch_len * 0.5;
    channel.push(prim(
        solid(cuboid_tapered([0.45, wall_h, 1.0], 0.0, Coat::Stone.into())),
        [ch_lo + 0.245, floor_ch + wall_h * 0.5 - 0.02, 0.0],
        id_quat(),
    ));
    let water_lo = ch_lo + 0.45;
    channel.push(prim(
        cuboid_tapered(
            [into_cast - 0.02 - water_lo, 0.55, 1.04],
            0.0,
            Coat::Water.into(),
        ),
        [(water_lo + into_cast) * 0.5, floor_ch + 0.275, 0.0],
        id_quat(),
    ));
    channel.push(cornice(top_hi, DEPTH_HI, into_cast, PIER_HI));
    // A gold key on blue along the channel, a red line along each cornice.
    let mut paint = Vec::new();
    for (e, turn) in [(-1.0, 0.0), (1.0, PI)] {
        paint.push(Band::Meander(Coat::Gold, Coat::Blue).run(
            [ch_len - 0.3, 0.52, 0.08],
            [ch_x + 0.05, floor_ch + 0.52, e * 0.955],
            quat_y(turn),
        ));
    }
    for (top, depth) in [(top_lo, DEPTH_LO), (top_hi, DEPTH_HI)] {
        paint.push(slab(
            [ch_len - 0.05, 0.08, depth + 0.06],
            [ch_x + 0.04, top - 0.36, 0.0],
            Coat::Red,
        ));
    }

    // ── Castellum ──
    let castellum = castellum(cx);

    // The root: a footing under the arcade, the castellum on its own.
    let run_lo = X0 - PIER_LO * 0.5;
    let run_hi = cx - CAST_W * 0.5;
    let mut root = footing(
        run_hi - run_lo,
        DEPTH_LO + 0.3,
        [(run_lo + run_hi) * 0.5, 0.0],
        CLEARANCE,
    );
    lower.push(cornice_lo);
    // The paved walk it strides along.
    lower.push(firm(slab(
        [run_hi - run_lo + 0.10, 0.44, DEPTH_LO + 0.46],
        [(run_lo + run_hi) * 0.5 - 0.03, -0.02, 0.0],
        Coat::Paving,
    )));
    attach(&mut root, castellum);
    let run = lower.into_iter().chain(upper).chain(channel).chain(paint);
    for part in bind_walls(run.chain(foot_of_it()).collect()) {
        attach(&mut root, part);
    }
    root
}

/// What has gathered along the arcade's foot: cypresses, vines on two piers,
/// poppies, jars, and the washing.
fn foot_of_it() -> Vec<Generator> {
    let mut parts = Vec::new();
    let pier = |i: usize| X0 + i as f32 * BAY;
    for (i, x, z, high) in [
        (1, pier(0) - 0.2, -2.6, 6.8),
        (2, pier(2) + 0.1, -2.7, 5.6),
        (3, pier(3), 2.7, 6.4),
        (4, pier(5) - 0.1, 2.6, 5.8),
        (5, pier(5) + 0.2, -2.7, 6.6),
    ] {
        parts.extend(cypress([x, -0.05, z], high, i));
    }
    for (i, turn) in [(1, 0.0), (4, 0.0), (2, PI)] {
        let face = DEPTH_LO / 2.0 - RING_PROUD;
        let vine = ivy(
            &[
                [0.25, 0.0, -face],
                [-0.20, 1.1, -face],
                [0.18, 2.2, -face],
                [-0.10, 3.3, -face],
                [0.22, 4.3, -face],
            ],
            34,
            i * 5,
        );
        parts.extend(carried(vine, [pier(i), 0.0, 0.0], quat_y(turn), 1.0));
    }
    for (i, x, z) in [
        (0, pier(1) + 1.6, -2.0),
        (1, pier(3) - 1.3, -2.2),
        (2, pier(4) + 1.5, 2.1),
        (3, pier(6) - 1.4, -2.2),
        (4, pier(0) + 1.7, 2.0),
    ] {
        parts.push(poppies([x, 0.0, z], 8, 0.50, 70 + i));
    }
    // The line, from pier to pier, and what hangs on it in the wind.
    let [from, to] = [pier(3) + PIER_LO / 2.0, pier(4) - PIER_LO / 2.0];
    let y = 2.55;
    parts.push(limb(
        &[
            [from - 0.05, y + 0.14, -0.6, 0.012],
            [(from + to) / 2.0, y, -0.6, 0.012],
            [to + 0.05, y + 0.14, -0.6, 0.012],
        ],
        [5, 4],
        Coat::Straw,
    ));
    for (k, (at, wide, long, coat)) in [
        (0.17, 0.62, 1.05, Coat::Red),
        (0.40, 0.80, 0.86, Coat::Cream),
        (0.63, 0.50, 1.20, Coat::Blue),
        (0.84, 0.56, 0.90, Coat::Ochre),
    ]
    .into_iter()
    .enumerate()
    {
        let bend: f32 = 2.0 * at - 1.0;
        let hub = [from + (to - from) * at, y + 0.14 * bend.abs() - 0.012, -0.6];
        let sheet = |up: f32, off: f32, wide: f32, long: f32, coat: Coat| {
            slab([wide, long, 0.022], plus(hub, [0.0, up, off]), coat)
        };
        parts.push(turning(
            slab([wide, 0.045, 0.045], hub, coat),
            [1.0, 0.0, 0.0],
            windblown(16.0 + 2.0 * k as f32),
            vec![
                sheet(-long / 2.0, -0.016, wide - 0.01, long, coat),
                sheet(-long * 0.30, 0.014, wide - 0.03, long * 0.6, coat),
                sheet(-long + 0.09, -0.020, wide, 0.07, Coat::Cream),
            ],
        ));
    }
    parts.extend(dove([pier(2) + 1.0, 13.86, -0.72], 0.4, Coat::Cream));
    parts
}

/// The castellum divisorium: a square painted house the channel runs into at
/// its top. A niche with a nymph over the basin on its front, a door on the
/// side, windows above, a bronze dome.
fn castellum(cx: f32) -> Generator {
    let w = CAST_W;
    let fz = -w * 0.5; // the -Z face
    let depth = crate::catalogue::items::foundation::required_depth(CLEARANCE);
    // Its own footing, stopping short of the arcade's so their tops do not
    // overlap, and reaching forward under the basin.
    let base = foundation_block(w + 0.2, 8.3, [cx, -1.1], depth);
    let belt = |y: f32, high: f32, out: f32, coat: Coat| {
        slab([w + 2.0 * out, high, w + 2.0 * out], [cx, y, 0.0], coat)
    };
    // How high its walls go, under the entablature.
    let walls = 11.57;
    let mut parts = vec![
        firm(slab(
            [w, walls + 0.1, w],
            [cx, walls / 2.0, 0.0],
            Coat::CreamWall,
        )),
        firm(worn(
            [w + 0.5, 0.80, w + 0.5],
            0.04,
            [cx, 0.40, 0.0],
            Coat::Marble,
        )),
        firm(belt(1.75, 2.0, 0.03, Coat::RedWall)),
        belt(2.78, 0.09, 0.08, Coat::Gold),
        firm(worn(
            [w + 0.42, 0.26, w + 0.42],
            0.03,
            [cx, 6.95, 0.0],
            Coat::Marble,
        )),
        belt(6.77, 0.10, 0.12, Coat::Red),
        belt(6.45, 0.50, 0.03, Coat::Blue),
    ];
    parts.push(Band::Rosettes(Coat::Gold, Coat::Red).round_box(
        [w + 0.06, w + 0.06],
        [0.34, 0.06],
        0.01,
        [cx, 6.45, 0.0],
    ));
    for sx in [-1.0_f32, 1.0] {
        for sz in [-1.0_f32, 1.0] {
            parts.push(firm(slab(
                [0.62, walls - 0.7, 0.62],
                [
                    cx + sx * (w * 0.5 - 0.20),
                    0.7 + (walls - 0.7) * 0.5,
                    sz * (w * 0.5 - 0.20),
                ],
                Coat::Marble,
            )));
        }
    }
    let crown = Entablature {
        plan: [w + 0.10, w + 0.10],
        at: [cx, walls, 0.0],
        height: 1.05,
        frieze: Band::Lotus(Coat::Cream, Coat::Blue),
        reach: 0.30,
    };
    parts.extend(crown.build());
    // The dome on a low drum.
    let foot = crown.top() - 0.02;
    let r = 2.30;
    parts.push(firm(drum(
        r + 0.08,
        0.42,
        40,
        [cx, foot + 0.18, 0.0],
        Coat::Marble,
    )));
    parts.push(hoop(
        [r + 0.08, 0.05],
        [7, 40],
        [cx, foot + 0.34, 0.0],
        Coat::Red,
    ));
    let shell: Vec<(f32, f32)> = (0..=7)
        .map(|i| {
            let a = FRAC_PI_2 * i as f32 / 7.0;
            (r * a.cos().max(0.0), r * 0.58 * a.sin())
        })
        .collect();
    parts.push(firm(thrown(
        &shell,
        40,
        [cx, foot + 0.38, 0.0],
        Coat::Verdigris,
    )));
    for (_, turn) in turns(10) {
        let (sin, cos) = turn.sin_cos();
        let rib: Vec<[f32; 4]> = (0..=4)
            .map(|i| {
                let a = (FRAC_PI_2 - 0.10) * i as f32 / 4.0;
                let out = r * a.cos() + 0.012;
                [
                    cx + out * sin,
                    foot + 0.40 + r * 0.58 * a.sin(),
                    -out * cos,
                    0.042,
                ]
            })
            .collect();
        parts.push(limb(&rib, [6, 3], Coat::Gold));
    }
    parts.push(boss(
        [0.20, 0.30, 0.20],
        [8, 14],
        [cx, foot + 0.38 + r * 0.58 + 0.20, 0.0],
        Coat::Gold,
    ));
    // The niche: blue, under an arch, the nymph in it on her pedestal.
    let spring = 4.75;
    parts.push(
        Relief::new(1.0)
            .oval(Coat::Blue, [0.0; 3], [0.98, 0.98], 0.10, 0.0)
            .bar(Coat::Blue, [0.0, -1.55, 0.01], [1.96, 3.12, 0.10], 0.0)
            .bar(Coat::Cream, [-1.12, -1.55, -0.06], [0.30, 3.10, 0.30], 0.0)
            .bar(Coat::Cream, [1.12, -1.55, -0.06], [0.30, 3.10, 0.30], 0.0)
            .bar(Coat::Gold, [-1.12, -0.04, -0.08], [0.40, 0.14, 0.38], 0.0)
            .bar(Coat::Gold, [1.12, -0.04, -0.08], [0.40, 0.14, 0.38], 0.0)
            .at([cx, spring, fz - 0.03], id_quat()),
    );
    parts.push(arch(
        0.97,
        [0.30, 0.30],
        13,
        Coat::Red,
        [cx, spring, fz - 0.06],
        0.0,
    ));
    let sill = 1.55;
    parts.push(firm(worn(
        [2.7, 0.92, 0.85],
        0.04,
        [cx, sill - 0.44, fz - 0.35],
        Coat::Marble,
    )));
    let nymph = Goddess {
        gown: Coat::Cream,
        mantle: Coat::Blue,
        holds: Holds::Jar,
        wings: false,
    };
    let size = 1.72;
    parts.extend(nymph.at([cx, sill, fz - 0.42], size, id_quat()));
    let jar = Amphora {
        foot: [cx - 0.36, sill + 1.46 * size, fz - 0.45],
        radius: 0.20,
        height: 0.62,
    };
    parts.extend(jar.of(Coat::Gold));
    // Lions on both sides of her spill into the basin.
    let basin_z = fz - 1.75;
    let brim = 0.80;
    let mut spill = Relief::new(1.0);
    for e in [-1.0, 1.0] {
        let x = e * 0.92;
        spill = spill
            .oval(Coat::Gold, [x, 1.16, 0.0], [0.23, 0.23], 0.12, 0.0)
            .oval(Coat::Ochre, [x, 1.16, -0.05], [0.15, 0.16], 0.16, 0.0)
            .oval(Coat::Gold, [x, 1.11, -0.10], [0.075, 0.065], 0.20, 0.0)
            .oval(Coat::Black, [x, 1.09, -0.12], [0.030, 0.030], 0.20, 0.0)
            .tube(
                Coat::Water,
                [x, 1.08, -0.18],
                [x, 0.98, -0.44],
                [0.030, 0.036],
            )
            .tube(
                Coat::Water,
                [x, 0.99, -0.43],
                [x, 0.62, -0.60],
                [0.036, 0.050],
            );
        for d in [-1.0, 1.0] {
            spill = spill.oval(
                Coat::Black,
                [x + d * 0.055, 1.20, -0.08],
                [0.020, 0.020],
                0.14,
                0.0,
            );
        }
    }
    parts.push(spill.at([cx, 0.0, fz - 0.80], id_quat()));
    // The upper storey: windows, wreaths; the door on the free side.
    for (turn, out) in [(0.0, w / 2.0), (RIGHT, w / 2.0), (PI, w / 2.0)] {
        let facing = quat_y(turn);
        let on = |x: f32, y: f32, off: f32| {
            plus(
                [cx, y, 0.0],
                crate::catalogue::items::util::turned(facing, [x, 0.0, -out - off]),
            )
        };
        parts.push(window(
            [0.86, 1.70],
            on(0.0, 9.25, 0.005),
            turn,
            [Coat::Cream, Coat::Bronze],
        ));
        let mut fields = Relief::new(1.0);
        for x in [-1.50, 1.50] {
            fields = fields
                .bar(Coat::Gold, [x, 0.0, 0.0], [1.16, 2.70, 0.05], 0.0)
                .bar(Coat::RedField, [x, 0.0, -0.012], [1.04, 2.58, 0.05], 0.0);
        }
        parts.push(fields.at(on(0.0, 9.25, 0.01), facing));
        for x in [-1.50, 1.50] {
            parts.extend(wreath(on(x, 9.45, 0.08), 0.33, facing));
        }
    }
    parts.extend(door(
        [1.10, 2.20],
        [cx + w / 2.0 + 0.075, 0.80, 0.0],
        RIGHT,
        [Coat::Blue, Coat::Cream],
    ));
    for (i, deep) in [0.76, 0.38].into_iter().enumerate() {
        let high = 0.28 * (i as f32 + 1.0);
        parts.push(firm(worn(
            [deep, high + 0.1 + 0.03 * i as f32, 2.0 - 0.3 * i as f32],
            0.03,
            [
                cx + w / 2.0 + 0.24 - 0.02 * i as f32 + deep / 2.0,
                high / 2.0 - 0.05 - 0.015 * i as f32,
                0.0,
            ],
            Coat::Marble,
        )));
    }
    // The back: a tall painted field where the arcade does not hide it.
    let mut back = Relief::new(1.0)
        .bar(Coat::Gold, [0.0; 3], [3.70, 2.70, 0.05], 0.0)
        .bar(Coat::Blue, [0.0, 0.0, -0.012], [3.54, 2.54, 0.05], 0.0);
    for i in 0..5 {
        let x = -1.24 + 0.62 * i as f32;
        back = back
            .oval(Coat::Cream, [x, 0.38, -0.024], [0.24, 0.52], 0.05, 0.0)
            .oval(Coat::Gold, [x, -0.62, -0.024], [0.15, 0.30], 0.05, 0.0);
    }
    parts.push(back.at([cx, 4.55, w / 2.0 + 0.01], quat_y(PI)));

    // The basin, brimming.
    let mut basin = nest(
        firm(slab([4.6, 0.30, 2.0], [cx, 0.05, basin_z], Coat::Marble)),
        {
            let mut walls = Vec::new();
            for sz in [-1.0_f32, 1.0] {
                walls.push(firm(worn(
                    [5.04, brim, 0.32],
                    0.03,
                    [cx, brim / 2.0, basin_z + sz * 1.0],
                    Coat::Marble,
                )));
            }
            for sx in [-1.0_f32, 1.0] {
                walls.push(firm(worn(
                    [0.30, brim - 0.012, 1.9],
                    0.03,
                    [cx + sx * 2.35, brim / 2.0, basin_z],
                    Coat::Marble,
                )));
            }
            walls.push(slab(
                [4.5, 0.12, 1.8],
                [cx, brim - 0.16, basin_z],
                Coat::Water,
            ));
            walls.push(Band::Lotus(Coat::Cream, Coat::Blue).run(
                [4.7, 0.36, 0.07],
                [cx, 0.44, basin_z - 1.18],
                id_quat(),
            ));
            walls.extend(dove([cx + 1.6, brim, basin_z - 1.0], 2.4, Coat::Cream));
            walls
        },
    );
    basin.audio = crate::catalogue::items::fx::water_trickle();
    parts.push(basin);
    nest(base, bind_walls(parts))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::overhaul::{assert_no_z_fighting, assert_nothing_floats};
    use crate::catalogue::items::util::assert_sanitize_stable;

    #[test]
    fn build_round_trips_through_sanitize() {
        assert_sanitize_stable(&Aqueduct.build(""), "aqueduct");
    }

    #[test]
    fn nothing_z_fights() {
        assert_no_z_fighting(&Aqueduct.build(""), "aqueduct");
    }

    #[test]
    fn nothing_floats() {
        assert_nothing_floats(&Aqueduct.build(""), "aqueduct");
    }

    /// The run is 36 to 44 m long and 12 to 16 m tall, along X.
    #[test]
    fn it_spans_a_valley() {
        let solids = crate::catalogue::items::measure::solids(&Aqueduct.build(""));
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for s in &solids {
            for i in 0..3 {
                lo[i] = lo[i].min(s.bounds.min[i]);
                hi[i] = hi[i].max(s.bounds.max[i]);
            }
        }
        let len = hi[0] - lo[0];
        assert!((36.0..=44.0).contains(&len), "{len} m long");
        assert!((12.0..=16.0).contains(&hi[1]), "{} m tall", hi[1]);
        assert!(hi[2] - lo[2] < 12.0, "{} m deep", hi[2] - lo[2]);
    }

    #[test]
    fn record_stays_inside_the_budget() {
        let bytes = crate::pds::record_size::serialized_record_bytes(&Aqueduct.build(""))
            .expect("serialises");
        eprintln!("aqueduct record: {bytes} B");
        assert!(bytes < 80 * 1024, "{bytes} B");
    }
}
