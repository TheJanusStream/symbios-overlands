//! Beached hulk - a Post-Apocalypse secondary that leads a shore holdout
//! (#972): a coaster the sea put on the sand, and the village on her. She
//! lies on her keel with her bow to the water (-Z); her upper strakes have
//! been painted turquoise again as far as the ladders reached, below that
//! she is rust. On deck stand a yellow hut, a greenhouse on its roof and a
//! garden on the forecastle; the bridge aft is the hall, the crane lifts
//! the watering, and she is dressed overall, from stem to masthead to stern.
//!
//! The hull is two half-cylinders laid along Z, round side down: a straight
//! midbody, and a bow whose beam tapers to a point while its depth holds, so
//! it closes on a raked stem rather than a spoon. Her paint is the same two
//! shapes a little larger, cut to a band under the deck line. Everything
//! aboard hangs off the deck, so a ruined holdout leans the ship as one.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::fire::{Blaze, Fire};
use crate::catalogue::items::fx::light::{Lamp, lit_at};
use crate::catalogue::items::util::{
    attach, boss, cuboid_tapered_xz, cushion, cylinder_tapered, drum, firm, footing, hoop, id_quat,
    jitter, limb, nest, plus, prim, prim_scaled, quat_mul, quat_x, quat_y, quat_z, slab, tipped,
    turned, turns, with_cut,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp2, Fp4, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{BONE, CORAL, Coat, DENIM, Hue, RUST, SUN, TURQUOISE};
use super::fx;
use super::garden::{bush, flowers, grass, lettuce, sunflower, tomato};
use super::salvage::{
    bathtub, bound, bunting, door_leaf, lights, oil_drum, quilt, ring, rod, stamped, tyre,
    umbrella, windmill,
};
use super::stencils::{Sign, hand, sign, sun};
use super::yard::{door, porthole, stair, window};

/// Spacing circle the settlement keeps round the hulk.
const CLEARANCE: f32 = 14.5;

/// Half the hull's beam and its depth from the deck line to the keel.
const BEAM: f32 = 4.5;
const DEPTH: f32 = 5.0;
/// Height of the deck line - the hull's cut plane - above grade. The keel
/// lies 0.6 m into the sand.
const DECK: f32 = 4.4;
/// The midbody runs from `MID_FWD` to the transom at `MID_AFT`; the bow from
/// `MID_FWD` forward to its stem at `BOW_TIP`.
const MID_FWD: f32 = -3.5;
const MID_AFT: f32 = 12.5;
const BOW_TIP: f32 = -12.5;
/// How much of its depth the bow keeps at the stem.
const STEM_DEPTH: f32 = 0.75;
/// Top of the deck planking amidships and of the raised forecastle.
pub(in crate::catalogue::items) const DECK_TOP: f32 = DECK + 0.05;
/// How high over the deck the wheelhouse worklight's light stands (m).
const WORKLIGHT_OVER_DECK: f32 = 6.0;
const FORE_TOP: f32 = DECK + 0.65;

/// Where the mast stands, and its height above the deck.
const MAST_Z: f32 = -2.0;
const MAST_H: f32 = 13.2;
/// Floor of the lookout nest.
const NEST_Y: f32 = DECK_TOP + 9.6;

pub struct BeachedHulk;

impl CatalogueEntry for BeachedHulk {
    fn slug(&self) -> &'static str {
        "beached_hulk"
    }
    fn name(&self) -> &'static str {
        "Beached Hulk"
    }
    fn description(&self) -> &'static str {
        "Coaster aground, painted turquoise again: huts and a greenhouse on deck, flags from stem to stern."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// A wreck lies where the sea left it.
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Shore
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::PostApoc]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::POSTAPOC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 52.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The rotation that lays a cylinder's axis along +Z.
fn along_z() -> Fp4 {
    quat_x(FRAC_PI_2)
}

/// The turn that brings the front of a flat thing to a flank, `side` 1 for
/// +X.
fn outboard(side: f32) -> Fp4 {
    quat_y(-side * FRAC_PI_2)
}

/// Half-width of the midbody's hull at `below` metres under the deck line.
fn hull_half_width(below: f32) -> f32 {
    BEAM * (1.0 - (below / DEPTH).powi(2)).max(0.0).sqrt()
}

/// The two halves of the hull `grow` larger than she is, between two turns
/// of its half round: 0 is the deck line on one side, 0.25 the keel, 0.5
/// the deck line on the other.
fn hull_shell(grow: f32, round: [f32; 2], coat: Coat) -> [Generator; 2] {
    let r = BEAM + grow;
    let squash = [1.0, 1.0, (DEPTH + grow) / r];
    let mid_len = MID_AFT - MID_FWD + grow;
    let bow_len = MID_FWD - BOW_TIP;
    let shell = |long: f32| {
        with_cut(
            cylinder_tapered(r, long, 28, 0.0, coat.into()),
            round,
            [0.0, 1.0],
            0.0,
        )
    };
    let midbody = prim_scaled(
        shell(mid_len),
        [0.0, DECK, (MID_FWD + MID_AFT) * 0.5],
        along_z(),
        squash,
    );
    // The bow: the same section, its beam drawn to a point at the stem while
    // its depth holds three quarters, turned to run forward to -Z.
    let mut bow_kind = shell(bow_len);
    if let Some(t) = bow_kind.torture_mut() {
        t.taper = Fp2([0.96, 1.0 - STEM_DEPTH]);
    }
    let bow = prim_scaled(
        bow_kind,
        [0.0, DECK, (MID_FWD + BOW_TIP) * 0.5],
        quat_mul(quat_y(PI), along_z()),
        squash,
    );
    [midbody, bow]
}

/// A lean of `len` along a run from `from` toward `to` in plan: the yaw that
/// turns a box's local Z onto it.
fn yaw_to(from: [f32; 3], to: [f32; 3]) -> Fp4 {
    quat_y((to[0] - from[0]).atan2(to[2] - from[2]))
}

/// The hull and what is painted and hung on it: her bands, tyres for
/// fenders, the suns on her bow, the door and its gangway, the stem, the
/// anchor.
fn hull() -> Vec<Generator> {
    let mut v: Vec<Generator> = hull_shell(0.0, [0.0, 0.5], Coat::Worn(Hue::Rust))
        .into_iter()
        .map(firm)
        .collect();
    for ([low, high, grow], coat) in [
        ([0.003, 0.076, 0.030], Coat::Worn(Hue::Turquoise)),
        ([0.076, 0.090, 0.036], BONE),
    ] {
        v.extend(hull_shell(grow, [low, high], coat));
        v.extend(hull_shell(grow, [0.5 - high, 0.5 - low], coat));
    }
    let mid_len = MID_AFT - MID_FWD;
    let mid_z = (MID_FWD + MID_AFT) * 0.5;
    for side in [-1.0_f32, 1.0] {
        // Rubbing strake a hand under the deck line.
        let x = hull_half_width(0.35) + 0.06;
        v.push(tipped(
            drum(0.10, mid_len - 0.3, 10, [side * x, DECK - 0.35, mid_z], SUN),
            along_z(),
        ));
        // Tyres hung out for fenders, a rope to each.
        for (k, z) in [-1.6, 3.2, 9.4].into_iter().enumerate() {
            let below = 1.45 + 0.12 * (k % 2) as f32;
            let at = [side * (hull_half_width(below) + 0.20), DECK - below, z];
            let coat = [Coat::Rubber, CORAL, BONE][k];
            v.push(ring(0.50, 0.28, at, quat_z(FRAC_PI_2 - side * 0.25), coat));
            v.push(rod(
                plus(at, [0.0, 0.42, 0.0]),
                [side * (BEAM + 0.06), DECK + 0.95, z],
                0.022,
                BONE,
            ));
        }
        // A sun on either bow, cut from road signs and bolted on.
        let along = 0.40;
        let z = MID_FWD - 9.0 * along;
        let beam = BEAM * (1.0 - 0.96 * along);
        let turn = quat_mul(
            quat_y(-side * (FRAC_PI_2 - f32::atan2(0.96 * BEAM, 9.0))),
            quat_x(-0.10),
        );
        let at = [side * (beam + 0.03), DECK - 0.92, z];
        v.extend(crate::catalogue::items::util::carried(
            sun(0.92, [0.0; 3], SUN, CORAL),
            at,
            turn,
            1.0,
        ));
        v.push(tipped(
            drum(
                0.45,
                0.30,
                16,
                plus(at, turned(turn, [0.0, 0.0, 0.13])),
                Coat::Iron,
            ),
            quat_mul(turn, quat_x(FRAC_PI_2)),
        ));
        // Two eyes of a hawse pipe forward of it.
        let z = -9.6;
        let beam = BEAM * (1.0 - 0.96 * (MID_FWD - z) / 9.0);
        v.push(tipped(
            hoop(
                [0.26, 0.09],
                [8, 18],
                [side * (beam + 0.02), DECK - 0.55, z],
                BONE,
            ),
            quat_mul(turn, quat_x(FRAC_PI_2)),
        ));
        v.push(tipped(
            drum(
                0.24,
                0.10,
                16,
                [side * (beam + 0.0), DECK - 0.55, z],
                Coat::Dark,
            ),
            quat_mul(turn, quat_x(FRAC_PI_2)),
        ));
    }
    v.extend(entry());

    // The stem bar the bow closes on.
    let stem_foot = DECK - DEPTH * STEM_DEPTH;
    v.push(firm(slab(
        [0.34, FORE_TOP + 0.9 - stem_foot, 0.34],
        [0.0, (stem_foot + FORE_TOP + 0.9) * 0.5, BOW_TIP + 0.12],
        TURQUOISE,
    )));
    // The chain out of the port hawse to an anchor lying half in the sand.
    let hawse = [-1.62, DECK - 0.62, -9.6];
    let anchor = [-3.4, 0.2, -14.2];
    v.push(limb(
        &[
            [hawse[0], hawse[1], hawse[2], 0.06],
            [-2.3, 2.0, -11.2, 0.06],
            [-2.9, 0.62, -12.9, 0.06],
            [anchor[0], anchor[1], anchor[2], 0.06],
        ],
        [8, 5],
        Coat::Iron,
    ));
    v.push(tipped(
        slab([0.24, 0.24, 1.9], [anchor[0], 0.14, anchor[2] - 0.8], CORAL),
        quat_y(0.3),
    ));
    v.push(limb(
        &[
            [anchor[0] - 1.32, 0.42, anchor[2] - 0.95, 0.05],
            [anchor[0] - 0.22, 0.04, anchor[2] - 1.84, 0.15],
            [anchor[0] + 0.98, 0.42, anchor[2] - 1.70, 0.05],
        ],
        [10, 6],
        CORAL,
    ));
    v
}

/// The door let into her starboard (+X) side low down, and the gangway up to
/// it from the sand, lamps along its rail.
fn entry() -> Vec<Generator> {
    let mut v = Vec::new();
    let door_below = 2.9;
    let door_x = hull_half_width(door_below);
    let door_z = 5.5;
    let sill_y = DECK - door_below - 0.72;
    // A house door in a frame of its own, for the side leans away from it.
    v.push(firm(slab(
        [1.10, 2.70, 1.80],
        [door_x - 0.28, sill_y + 1.10, door_z],
        Coat::PaintedBoards(Hue::Sun, 0.16),
    )));
    v.extend(door(
        [1.0, 1.96],
        [door_x + 0.285, sill_y + 0.02, door_z],
        outboard(1.0),
        [CORAL, BONE],
        Coat::Room,
    ));
    let sill = [door_x + 0.1, sill_y - 0.03, door_z];
    let foot = [door_x + 3.4, 0.05, door_z];
    let run = [foot[0] - sill[0], foot[1] - sill[1]];
    let long = run[0].hypot(run[1]);
    let turn = quat_z(run[1].atan2(run[0]));
    let middle = [(sill[0] + foot[0]) * 0.5, (sill[1] + foot[1]) * 0.5, door_z];
    v.push(tipped(
        firm(slab([long, 0.10, 1.2], middle, Coat::Boards(0.2))),
        turn,
    ));
    for i in 0..8 {
        let t = (i as f32 + 0.5) / 8.0 - 0.5;
        v.push(tipped(
            slab(
                [0.07, 0.03, 1.12],
                plus(middle, turned(turn, [t * long, 0.058, 0.0])),
                if i % 2 == 0 { SUN } else { BONE },
            ),
            turn,
        ));
    }
    for z in [-0.60, 0.60] {
        let (a, b) = (plus(sill, [0.32, 0.0, z]), plus(foot, [-0.10, -0.1, z]));
        v.push(rod(a, plus(a, [0.0, 1.0, 0.0]), 0.032, Coat::Steel));
        v.push(rod(b, plus(b, [0.0, 1.12, 0.0]), 0.032, Coat::Steel));
        v.extend(lights(
            plus(a, [0.0, 1.0, 0.0]),
            plus(b, [0.0, 1.10, 0.0]),
            0.16,
            5,
        ));
    }
    v
}

/// The bulwarks round the deck: straight down the midbody, raised and
/// converging round the forecastle to the stem; quilts mend them.
fn bulwarks() -> Vec<Generator> {
    let mut v = Vec::new();
    let mid_len = MID_AFT - MID_FWD;
    let mid_z = (MID_FWD + MID_AFT) * 0.5;
    let x = BEAM - 0.12;
    let quilted = [BONE, SUN, TURQUOISE, CORAL, BONE, DENIM];
    for side in [-1.0_f32, 1.0] {
        v.push(firm(slab(
            [0.12, 1.25, mid_len - 0.3],
            [side * x, DECK + 0.5, mid_z],
            Coat::Worn(Hue::Turquoise),
        )));
        v.push(slab(
            [0.22, 0.09, mid_len - 0.32],
            [side * x, DECK + 1.15, mid_z],
            BONE,
        ));
        v.extend(stamped(
            quilt([4.4, 0.98], [7, 2], &quilted, 7),
            [
                side * (x + 0.085),
                DECK + 0.58,
                if side > 0.0 { 1.2 } else { 6.2 },
            ],
            outboard(side),
        ));
        let from = [side * (x - 0.2), FORE_TOP, MID_FWD];
        let to = [side * 0.12, FORE_TOP, BOW_TIP + 0.4];
        let len = ((to[0] - from[0]).powi(2) + (to[2] - from[2]).powi(2)).sqrt();
        let middle = [
            (from[0] + to[0]) * 0.5,
            FORE_TOP + 0.5,
            (from[2] + to[2]) * 0.5,
        ];
        v.push(tipped(
            firm(slab([0.12, 1.3, len], middle, TURQUOISE)),
            yaw_to(from, to),
        ));
        v.push(tipped(
            slab(
                [0.22, 0.09, len - 0.08],
                plus(middle, [0.0, 0.68, 0.0]),
                SUN,
            ),
            yaw_to(from, to),
        ));
    }
    // Transom rail across the stern, a little lower than the bulwarks it
    // runs between, and hands on it.
    v.push(firm(slab(
        [2.0 * x, 1.19, 0.12],
        [0.0, DECK + 0.5, MID_AFT - 0.2],
        TURQUOISE,
    )));
    for (i, coat) in [SUN, CORAL, BONE, DENIM, SUN].into_iter().enumerate() {
        let at = [1.5 * (i as f32 - 2.0), DECK + 0.52, MID_AFT - 0.128];
        v.push(hand(
            0.62,
            at,
            quat_mul(quat_y(PI), quat_z(0.3 * jitter(i, 3))),
            coat,
        ));
    }
    v
}

/// The yellow hut amidships, its roof the greenhouse's floor.
fn hut() -> Vec<Generator> {
    let [w, h, d] = [4.6, 2.6, 4.2];
    let at = [-0.2, DECK_TOP, 2.8];
    let front = at[2] - d / 2.0;
    let mut v = vec![firm(slab(
        [w, h, d],
        plus(at, [0.0, h / 2.0 - 0.02, 0.0]),
        Coat::PaintedBoards(Hue::Sun, 0.18),
    ))];
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        v.push(slab(
            [0.16, h, 0.16],
            plus(at, [x * w / 2.0, h / 2.0 - 0.01, z * d / 2.0]),
            BONE,
        ));
    }
    let on = |x: f32, y: f32| [at[0] + x, DECK_TOP + y, front - 0.012];
    v.extend(door(
        [0.92, 1.96],
        on(-1.30, 0.0),
        id_quat(),
        [TURQUOISE, BONE],
        Coat::Room,
    ));
    v.extend(window(
        [1.50, 1.0],
        on(0.72, 1.42),
        id_quat(),
        BONE,
        Coat::Room,
    ));
    v.push(slab(
        [1.66, 0.22, 0.30],
        plus(on(0.72, 0.72), [0.0, 0.0, -0.14]),
        CORAL,
    ));
    v.push(slab(
        [1.56, 0.03, 0.22],
        plus(on(0.72, 0.822), [0.0, 0.0, -0.14]),
        Coat::Soil,
    ));
    for (salt, x) in [0.28, 1.16].into_iter().enumerate() {
        let foot = plus(on(x, 0.84), [0.0, 0.0, -0.14]);
        v.extend(flowers(foot, 0.24, 0.42, 6, [CORAL, SUN], salt));
    }
    for side in [-1.0, 1.0] {
        let out = outboard(side);
        let x = at[0] + side * (w / 2.0 + 0.012);
        v.extend(window(
            [1.10, 0.90],
            [x, DECK_TOP + 1.45, at[2] + 0.6],
            out,
            BONE,
            Coat::Honey,
        ));
        v.extend(stamped(
            door_leaf(CORAL, Coat::Honey),
            [x + side * 0.05, DECK_TOP + 1.42, at[2] - 1.0],
            out,
        ));
    }
    // The floor over it, wider than the hut, and the glasshouse of bed
    // frames and bus windows.
    let floor = DECK_TOP + h;
    v.push(firm(slab(
        [5.3, 0.14, 4.7],
        [at[0], floor + 0.04, at[2] - 0.05],
        Coat::Boards(0.18),
    )));
    let top = floor + 0.11;
    let [gw, gh, gd] = [3.4, 1.75, 2.9];
    let c = [at[0] + 0.45, top, at[2] + 0.35];
    let corner = |x: f32, y: f32, z: f32| [c[0] + x * gw / 2.0, top + y, c[2] + z * gd / 2.0];
    for z in [-1.0, 1.0] {
        for i in 0..5 {
            let x = -1.0 + 0.5 * i as f32;
            v.push(rod(corner(x, -0.03, z), corner(x, gh, z), 0.042, BONE));
            v.push(rod(
                corner(x, gh, z),
                corner(x, gh + 0.95, 0.0),
                0.036,
                BONE,
            ));
        }
        for y in [0.06, 0.92, gh] {
            v.push(rod(corner(-1.0, y, z), corner(1.0, y, z), 0.036, BONE));
        }
    }
    v.push(rod(
        corner(-1.04, gh + 0.95, 0.0),
        corner(1.04, gh + 0.95, 0.0),
        0.055,
        SUN,
    ));
    for x in [-1.0, 1.0] {
        for y in [0.06, 0.92, gh] {
            v.push(rod(corner(x, y, -1.0), corner(x, y, 1.0), 0.036, BONE));
        }
    }
    // Here and there a pane, clear or of a bottle's green.
    for (i, (x, up, side)) in [
        (-0.75, 0.0, -1.0),
        (0.25, 0.0, -1.0),
        (0.75, 0.0, -1.0),
        (-0.25, 0.0, 1.0),
        (0.75, 0.0, 1.0),
    ]
    .into_iter()
    .enumerate()
    {
        let slope = f32::atan2(0.95, gd / 2.0);
        let long = 0.95_f32.hypot(gd / 2.0) - 0.08;
        let turn = quat_mul(quat_y(if side < 0.0 { 0.0 } else { PI }), quat_x(-slope));
        let at = corner(x, gh + 0.475 + 0.045 + up, side * 0.5);
        let coat = if i % 3 == 1 { Coat::Mint } else { Coat::Clear };
        v.push(tipped(slab([gw / 4.0 - 0.07, 0.022, long], at, coat), turn));
    }
    // What grows in it: beds along both sides.
    for z in [-0.62, 0.62] {
        v.push(slab(
            [3.0, 0.42, 0.62],
            [c[0], top + 0.20, c[2] + z * 1.45],
            Coat::Wood,
        ));
        v.push(slab(
            [2.9, 0.04, 0.54],
            [c[0], top + 0.412, c[2] + z * 1.45],
            Coat::Soil,
        ));
        for i in 0..4 {
            let foot = [c[0] - 1.08 + 0.72 * i as f32, top + 0.43, c[2] + z * 1.45];
            v.extend(tomato(foot, 1.10, 6, i % 2 + 1));
        }
    }
    v
}

/// The bridge aft, white over rust again: its block, the wheelhouse on it
/// with a worklight, and the funnel in new colours.
fn bridge() -> Vec<Generator> {
    let (w, h, d) = (7.2_f32, 3.2_f32, 3.8_f32);
    let z = MID_AFT - 0.4 - d * 0.5;
    let front = z - d * 0.5;
    let top = DECK_TOP + h;
    let mut v = vec![
        firm(slab(
            [w, h, d],
            [0.0, DECK_TOP + h * 0.5 - 0.02, z],
            Coat::Worn(Hue::Bone),
        )),
        slab([w + 0.05, 0.30, d + 0.05], [0.0, DECK_TOP + 0.52, z], CORAL),
        slab([w + 0.30, 0.14, d + 0.34], [0.0, top + 0.02, z], TURQUOISE),
    ];
    // A row of windows across her front, no two of one make.
    for i in 0..5 {
        if i == 2 {
            continue;
        }
        let x = -2.6 + i as f32 * 1.3;
        let (frame, glass) = match i {
            0 => (TURQUOISE, Coat::Room),
            1 => (SUN, Coat::Honey),
            3 => (SUN, Coat::Room),
            _ => (TURQUOISE, Coat::Glass),
        };
        v.extend(window(
            [0.88, 0.88],
            [x, DECK_TOP + h * 0.60, front - 0.012],
            id_quat(),
            frame,
            glass,
        ));
    }
    v.extend(door(
        [1.0, 2.02],
        [0.0, DECK_TOP, front - 0.012],
        id_quat(),
        [CORAL, SUN],
        Coat::Room,
    ));
    for side in [-1.0, 1.0] {
        for (k, dz) in [-1.1, 0.0, 1.1].into_iter().enumerate() {
            let at = [side * (w / 2.0 + 0.010), DECK_TOP + h * 0.60, z + dz];
            let glass = if k == 1 { Coat::Honey } else { Coat::Room };
            v.extend(porthole(at, -side * FRAC_PI_2, 0.28, glass));
        }
    }
    // Wheelhouse, a row of old bus windows round its front.
    let (ww, wh, wd) = (4.6_f32, 2.3_f32, 2.4_f32);
    let wz = z - 0.3;
    let wf = wz - wd * 0.5;
    v.push(firm(slab(
        [ww, wh, wd],
        [0.0, top + wh * 0.5, wz],
        Coat::Worn(Hue::Turquoise),
    )));
    for i in 0..5 {
        let glass = [Coat::Room, Coat::Glass, Coat::Room, Coat::Honey, Coat::Room][i];
        let at = [1.70 - 0.85 * i as f32, top + wh * 0.62, wf - 0.012];
        v.extend(window([0.72, 0.78], at, id_quat(), BONE, glass));
    }
    for side in [-1.0, 1.0] {
        v.extend(window(
            [1.30, 0.78],
            [side * (ww * 0.5 + 0.012), top + wh * 0.62, wz],
            outboard(side),
            BONE,
            Coat::Room,
        ));
    }
    v.push(firm(slab(
        [ww + 0.6, 0.14, wd + 0.7],
        [0.0, top + wh + 0.05, wz],
        BONE,
    )));
    v.push(slab(
        [ww + 0.50, 0.16, 0.06],
        [0.0, top + wh - 0.10, wf - 0.29],
        SUN,
    ));
    // Steps up her starboard side to the wheelhouse deck.
    v.extend(stair(
        [w / 2.0 + 0.36, DECK_TOP, z - 1.75],
        quat_y(PI),
        8,
        [0.40, 0.36, 0.62],
        [Coat::Wood, SUN],
    ));
    // The funnel behind the wheelhouse: yellow, a white band, a hand.
    let fz = z + 1.35;
    v.push(firm(drum(0.75, 2.9, 24, [0.0, top + 1.42, fz], SUN)));
    v.push(drum(0.765, 0.84, 24, [0.0, top + 1.72, fz], BONE));
    v.push(drum(0.79, 0.34, 24, [0.0, top + 2.76, fz], Coat::Dark));
    for side in [-1.0, 1.0] {
        v.push(hand(
            0.62,
            [side * 0.785, top + 1.72, fz],
            outboard(side),
            CORAL,
        ));
    }
    v
}

/// The worklight on the wheelhouse's roof: its light shines forward and down
/// over the well deck from just in front of the wheelhouse, where the roof
/// under the lamp does not take the hot spot of its beam (no light casts a
/// shadow), and meets the deck 8.5 m along its aim (#1923).
fn worklight() -> Vec<Generator> {
    let d = 3.8_f32;
    let z = MID_AFT - 0.4 - d * 0.5;
    let wz = z - 0.3;
    let roof = DECK_TOP + 3.2 + 2.3;
    vec![
        drum(0.06, 1.0, 10, [1.4, roof + 0.55, wz - 0.6], Coat::Steel),
        tipped(
            drum(0.30, 0.22, 20, [1.4, roof + 1.10, wz - 0.72], CORAL),
            quat_x(FRAC_PI_2 - 0.45),
        ),
        lit_at(
            tipped(
                cushion(
                    [0.25, 0.10, 0.25],
                    [0.9, 1.0],
                    [8, 18],
                    [1.4, roof + 1.06, wz - 0.82],
                    Coat::Lamp,
                ),
                quat_x(FRAC_PI_2 - 0.45),
            ),
            Lamp::Flood {
                over: WORKLIGHT_OVER_DECK,
                aim: [0.0, -1.0, -1.0],
            },
            [1.4, DECK_TOP + WORKLIGHT_OVER_DECK, wz - 1.2 - 0.4],
        ),
    ]
}

/// The mast forward of the huts: its pole in bands, a yard with a sail
/// drying, the rungs up its back, the lookout's nest under an umbrella, the
/// red lamp - and the flags that dress her overall.
fn mast() -> Vec<Generator> {
    let top = DECK_TOP + MAST_H;
    let at = |y: f32| [0.0, y, MAST_Z];
    let mut v = vec![firm(prim(
        cylinder_tapered(0.22, MAST_H, 14, 0.3, BONE.into()),
        at(DECK_TOP + MAST_H * 0.5),
        id_quat(),
    ))];
    for (k, y) in [1.2, 3.6, 6.0, 8.3].into_iter().enumerate() {
        let r = 0.252 - 0.0050 * y;
        v.push(drum(
            r,
            0.55,
            16,
            at(DECK_TOP + y),
            if k % 2 == 0 { CORAL } else { TURQUOISE },
        ));
    }
    let mut y = DECK_TOP + 0.5;
    while y < NEST_Y - 0.2 {
        v.push(slab([0.5, 0.05, 0.2], [0.0, y, MAST_Z + 0.24], Coat::Wood));
        y += 0.7;
    }
    let yard_y = NEST_Y - 2.4;
    v.push(rod(
        [-2.4, yard_y, MAST_Z],
        [2.4, yard_y, MAST_Z],
        0.085,
        Coat::Wood,
    ));
    // The lookout's nest: a drum of tin in stripes on a floor.
    v.push(firm(drum(1.1, 0.16, 20, at(NEST_Y), Coat::Wood)));
    for i in 0..14 {
        let turn = PI * 2.0 * i as f32 / 14.0;
        let coat = if i % 2 == 0 { SUN } else { BONE };
        let place = [1.08 * turn.sin(), NEST_Y + 0.55, MAST_Z + 1.08 * turn.cos()];
        v.push(tipped(
            slab([0.49, 1.06 - 0.02 * (i % 2) as f32, 0.05], place, coat),
            quat_y(turn),
        ));
    }
    v.extend(stamped(
        umbrella(1.75, [CORAL, BONE], 0.12),
        at(NEST_Y + 2.75),
        id_quat(),
    ));
    // Stays down to the bulwarks.
    for side in [-1.0, 1.0] {
        v.push(rod(
            at(top - 0.6),
            [side * (BEAM - 0.15), DECK + 1.1, MAST_Z + 3.0],
            0.028,
            Coat::Steel,
        ));
        v.push(rod(
            at(top - 2.9),
            [side * (BEAM - 0.15), DECK + 1.1, MAST_Z - 0.9],
            0.028,
            Coat::Steel,
        ));
    }
    // The red lamp on the pole's head.
    v.push(boss(
        [0.20, 0.24, 0.20],
        [10, 16],
        at(top + 0.14),
        Coat::Signal,
    ));
    v
}

/// Dressed overall: stem to masthead to stern, and sails cut into pennants.
fn flags() -> Vec<Generator> {
    let top = [0.0, DECK_TOP + MAST_H - 0.25, MAST_Z];
    let mut v = bunting(top, [0.0, FORE_TOP + 1.30, BOW_TIP + 0.15], 0.9, 20);
    v.extend(bunting(
        top,
        [0.0, DECK_TOP + 3.2 + 2.3 + 0.12, 8.0],
        0.8,
        18,
    ));
    // The drying sail, patched, on its yard.
    let yard_y = NEST_Y - 2.4;
    let cloths = [Hue::Bone, Hue::Coral, Hue::Bone, Hue::Turquoise];
    for (i, hue) in cloths.into_iter().enumerate() {
        let x = -2.05 + 0.48 * i as f32;
        let long = 2.1 + 0.25 * (i % 3) as f32;
        v.push(super::salvage::plate(
            [0.50, long, 0.024 + 0.006 * (i % 2) as f32],
            [x, yard_y - long / 2.0 - 0.06, MAST_Z - 0.01],
            id_quat(),
            Coat::Cloth(hue),
        ));
    }
    v
}

/// The crane on the starboard quarter: its post and cab, a jib swung out
/// over the side, and a tub of sunflowers it is lifting aboard.
fn crane() -> Vec<Generator> {
    let base = [2.95, DECK_TOP, 5.35];
    let post_h = 3.2;
    let head = [base[0], base[1] + post_h, base[2]];
    let tip = [8.0, DECK + 7.6, 2.4];
    let along = |t: f32| [0, 1, 2].map(|k| head[k] + (tip[k] - head[k]) * t);
    let mut v = vec![
        firm(drum(
            0.30,
            post_h,
            16,
            [base[0], base[1] + post_h * 0.5 - 0.02, base[2]],
            CORAL,
        )),
        firm(slab(
            [1.2, 1.2, 1.3],
            [base[0] + 0.25, base[1] + post_h + 0.1, base[2] + 0.45],
            SUN,
        )),
        rod(
            plus(head, [-0.3, 0.75, 0.5]),
            along(0.98),
            0.030,
            Coat::Steel,
        ),
        slab([0.26, 0.26, 0.20], tip, Coat::Iron),
    ];
    for i in 0..6 {
        let (a, b) = (i as f32 / 6.0, (i + 1) as f32 / 6.0);
        v.push(rod(
            along(a),
            along(b),
            0.150 - 0.012 * i as f32,
            if i % 2 == 0 { CORAL } else { BONE },
        ));
    }
    let load = [tip[0], 3.35, tip[2]];
    let hook = plus(load, [0.0, 1.70, 0.0]);
    v.push(rod(tip, hook, 0.020, Coat::Dark));
    v.extend(crate::catalogue::items::util::carried(
        bathtub(BONE, Coat::Soil),
        load,
        quat_y(0.5),
        1.0,
    ));
    let turn = quat_y(0.5);
    for (x, z) in [(-0.62, -0.26), (0.62, -0.26), (-0.62, 0.26), (0.62, 0.26)] {
        let rim = plus(load, plus([0.0, 0.62, 0.0], turned(turn, [x, 0.0, z])));
        v.push(rod(rim, hook, 0.014, Coat::Dark));
    }
    let bed = plus(load, [0.0, 0.66, 0.0]);
    v.extend(bush(plus(bed, [-0.30, 0.0, 0.05]), 0.24, 0.28, 5, 1));
    for (salt, x) in [0.38, -0.10].into_iter().enumerate() {
        let foot = plus(bed, [x, 0.0, 0.0]);
        v.extend(flowers(foot, 0.24, 0.42, 6, [CORAL, SUN], salt));
    }
    v
}

/// The fire on the deck ahead of the huts, in an oil drum.
fn barrel_fire(at: [f32; 2]) -> Generator {
    let foot = [at[0], DECK_TOP - 0.01, at[1]];
    let mut parts = oil_drum(foot, RUST, SUN, true);
    let body = firm(parts.remove(0));
    for (_, turn) in turns(5) {
        parts.push(tipped(
            drum(
                0.045,
                0.03,
                10,
                plus(foot, [0.296 * turn.cos(), 0.70, 0.296 * turn.sin()]),
                Coat::Ember,
            ),
            quat_mul(quat_y(-turn), quat_z(-FRAC_PI_2)),
        ));
    }
    let mut parts = bound(parts);
    parts.push(boss(
        [0.25, 0.20, 0.25],
        [8, 16],
        plus(foot, [0.0, 0.80, 0.0]),
        Coat::Ember,
    ));
    // Its coals lie down in the drum: the flames over them light the deck.
    parts.push(
        Fire::of(Blaze::Campfire, 1.4)
            .smoky(0.3)
            .lit(Lamp::Fire { over: 1.5 })
            .crackling(fx::fire_crackle())
            .at(plus(foot, [0.0, 0.96, 0.0]), 0x0B1C_F112),
    );
    nest(body, parts)
}

/// The garden on the forecastle, and the seats in the bow.
fn forecastle() -> Vec<Generator> {
    let mut v = Vec::new();
    for (i, [x, z]) in [[1.75, -5.2], [-1.75, -5.2], [1.05, -7.6], [-1.05, -7.6]]
        .into_iter()
        .enumerate()
    {
        let size = [1.0 - 0.15 * (i / 2) as f32, 0.40, 1.7];
        let at = [x, FORE_TOP + 0.18, z];
        v.push(firm(slab(size, at, [SUN, CORAL, BONE, TURQUOISE][i])));
        v.push(slab(
            [size[0] - 0.10, 0.04, 1.6],
            plus(at, [0.0, 0.195, 0.0]),
            Coat::Soil,
        ));
        for k in 0..3 {
            let foot = plus(at, [0.0, 0.21, -0.54 + 0.54 * k as f32]);
            match i {
                0 => v.extend(sunflower(foot, 1.6, 0.27, 0.2 * k as f32 - 0.3)),
                1 => v.extend(tomato(foot, 1.10, 6, k)),
                2 => v.extend(lettuce(foot, 0.27, k)),
                _ => {
                    v.extend(flowers(foot, 0.24, 0.42, 6, [CORAL, SUN], k));
                    v.extend(bush(foot, 0.24, 0.28, 5, k));
                }
            }
        }
    }
    v.extend(stamped(
        umbrella(1.35, [TURQUOISE, BONE], 2.2),
        [0.05, FORE_TOP + 2.18, -4.35],
        quat_z(0.05),
    ));
    v.push(firm(tyre(
        0.36,
        0.22,
        [-0.55, FORE_TOP + 0.10, -4.55],
        id_quat(),
        CORAL,
    )));
    v.push(cushion(
        [0.30, 0.07, 0.30],
        [0.5, 1.0],
        [6, 18],
        [-0.55, FORE_TOP + 0.22, -4.55],
        Coat::Cloth(Hue::Bone),
    ));
    v
}

/// The striped sail from the hut to the port bulwark, and washing.
fn sail() -> Vec<Generator> {
    let from = [-2.55, DECK_TOP + 2.42];
    let to = [-(BEAM - 0.12), DECK + 1.62];
    let run = [to[0] - from[0], to[1] - from[1]];
    let long = run[0].hypot(run[1]) + 0.25;
    let turn = quat_z(run[1].atan2(run[0]) + PI);
    let mut v = Vec::new();
    for i in 0..7 {
        let z = 1.0 + 0.58 * i as f32;
        let coat = if i % 2 == 0 { BONE } else { CORAL };
        v.push(tipped(
            slab(
                [long, 0.030 + 0.006 * (i % 2) as f32, 0.584],
                [(from[0] + to[0]) * 0.5, (from[1] + to[1]) * 0.5, z],
                coat,
            ),
            turn,
        ));
    }
    for z in [0.75, 4.75] {
        v.push(rod(
            [to[0], DECK + 1.0, z],
            [to[0], to[1] + 0.05, z],
            0.035,
            Coat::Steel,
        ));
    }
    v.push(rod(
        [to[0], to[1] - 0.04, 0.70],
        [to[0], to[1] - 0.04, 4.80],
        0.030,
        Coat::Steel,
    ));
    v
}

/// Everything aboard, nested under the deck planking so the ship holds
/// together.
fn ship() -> Generator {
    let mid_len = MID_AFT - MID_FWD;
    let mid_z = (MID_FWD + MID_AFT) * 0.5;
    let deck = firm(slab(
        [2.0 * (BEAM - 0.3), 1.0, mid_len - 0.2],
        [0.0, DECK_TOP - 0.5, mid_z],
        Coat::Boards(0.22),
    ));
    let mut parts = hull();
    // The raised forecastle deck, its beam drawn in with the bow's.
    let fore_len = MID_FWD - BOW_TIP - 0.6;
    parts.push(firm(prim(
        cuboid_tapered_xz(
            [2.0 * (BEAM - 0.3), fore_len, 1.6],
            [0.96, 0.0],
            Coat::Boards(0.22).into(),
        ),
        [0.0, FORE_TOP - 0.8, MID_FWD + 0.1 - fore_len * 0.5],
        quat_x(-FRAC_PI_2),
    )));
    parts.extend(bulwarks());
    parts.extend(hut());
    parts.extend(bridge());
    parts.extend(mast());
    parts.extend(flags());
    parts.extend(crane());
    parts.extend(forecastle());
    parts.extend(sail());
    parts.extend(ladder());
    parts.extend(on_deck());
    let mut parts = bound(parts);
    parts.push(windmill_aft());
    parts.extend(worklight());
    parts.push(barrel_fire([1.0, -2.6]));
    nest(deck, parts)
}

/// The windmill that charges the lamps, on a pole by the funnel.
fn windmill_aft() -> Generator {
    windmill(
        1.05,
        [-2.55, DECK_TOP + 3.2 + 3.05, 10.6],
        [CORAL, BONE],
        40.0,
    )
}

/// A few things the people of the ship have left on deck.
fn on_deck() -> Vec<Generator> {
    let mut v = Vec::new();
    // The windmill's pole.
    v.push(rod(
        [-2.55, DECK_TOP + 3.1, 10.75],
        [-2.55, DECK_TOP + 3.2 + 3.15, 10.75],
        0.055,
        Coat::Steel,
    ));
    // A drum of water, a tub with cabbages.
    let water = [-3.55, DECK_TOP - 0.01, 6.2];
    let mut drums = oil_drum(water, CORAL, SUN, false).into_iter();
    v.extend(drums.next().map(firm));
    v.extend(drums);
    let tub = [3.35, DECK_TOP, 0.7];
    v.extend(crate::catalogue::items::util::carried(
        bathtub(TURQUOISE, Coat::Soil),
        tub,
        quat_y(FRAC_PI_2),
        1.0,
    ));
    for (k, dz) in [-0.45, 0.0, 0.45].into_iter().enumerate() {
        v.extend(lettuce(plus(tub, [0.0, 0.66, dz]), 0.27, k));
    }
    v.extend(lights(
        [0.0, DECK_TOP + 3.0, MAST_Z + 0.15],
        [2.1, DECK_TOP + 2.55, 0.68],
        0.25,
        6,
    ));
    v
}

/// A ladder up the starboard side from the beach, its rails resting on the
/// bulwark.
fn ladder() -> Vec<Generator> {
    let mut v = Vec::new();
    let (lz0, lz1) = (-1.4_f32, -0.8_f32);
    let foot_x = 6.3;
    let top = [BEAM - 0.02, DECK + 1.24];
    for z in [lz0, lz1] {
        v.push(rod(
            [foot_x, -0.1, z],
            [top[0], top[1] + 0.1, z],
            0.055,
            Coat::Wood,
        ));
    }
    let rungs = 11;
    for i in 1..rungs {
        let f = i as f32 / rungs as f32;
        let at = [foot_x + (top[0] - foot_x) * f, top[1] * f];
        v.push(rod(
            [at[0], at[1], lz0 - 0.08],
            [at[0], at[1], lz1 + 0.08],
            0.032,
            if i % 2 == 0 { SUN } else { BONE },
        ));
    }
    v
}

/// Sand drifted against the hull where it lies, and what stands on the beach
/// round it.
fn beach() -> Vec<Generator> {
    let mut v = Vec::new();
    for side in [-1.0_f32, 1.0] {
        for (z, len) in [(-6.0_f32, 6.0_f32), (5.0, 9.0)] {
            v.push(tipped(
                boss([1.9, 0.75, len], [10, 28], [side * 2.6, 0.0, z], Coat::Sand),
                quat_y(side * 0.04),
            ));
        }
    }
    v.push(boss(
        [3.4, 0.8, 1.6],
        [10, 24],
        [0.0, 0.0, MID_AFT + 0.6],
        Coat::Sand,
    ));
    v
}

/// The garden and the signpost at the foot of the gangway.
fn ashore() -> Vec<Generator> {
    let mut v = Vec::new();
    for (i, (x, z, coat)) in [(5.9, 7.6, SUN), (-5.6, 7.2, CORAL)]
        .into_iter()
        .enumerate()
    {
        v.push(firm(tyre(0.46, 0.27, [x, 0.12, z], id_quat(), coat)));
        v.push(drum(0.30, 0.10, 16, [x, 0.17, z], Coat::Soil));
        let bed = [x, 0.22, z];
        match i {
            0 => v.extend(sunflower(bed, 1.9, 0.27, -0.6)),
            _ => v.extend(flowers(bed, 0.30, 0.46, 9, [CORAL, BONE], i)),
        }
    }
    let post = [7.9, 4.0];
    v.push(rod(
        [post[0], -0.4, post[1]],
        [post[0], 2.75, post[1]],
        0.045,
        Coat::Steel,
    ));
    v.extend(sign(
        Sign::Way(FRAC_PI_2),
        0.70,
        [post[0] + 0.065, 2.34, post[1]],
        outboard(1.0),
    ));
    for (i, [x, z]) in [
        [5.2, 9.6],
        [6.6, 6.7],
        [4.9, 2.2],
        [5.6, -3.4],
        [-5.0, 9.8],
        [-5.4, 1.4],
        [-5.0, -3.2],
        [3.6, -9.0],
        [2.6, 13.6],
        [-2.4, 13.8],
    ]
    .into_iter()
    .enumerate()
    {
        v.extend(grass([x, 0.0, z], 0.55 + 0.12 * (i % 2) as f32, i % 3));
    }
    v
}

fn build_tree() -> Generator {
    // The footing runs under the keel, inside the hull's bilge where the
    // shell meets the sand, and the drifted sand hides its ends.
    let mut root = footing(3.0, 16.6, [0.0, 3.8], CLEARANCE);
    root.audio = fx::desolate_wind();
    attach(&mut root, ship());
    for part in beach() {
        attach(&mut root, part);
    }
    for part in bound(ashore()) {
        attach(&mut root, part);
    }
    attach(&mut root, fx::ash_drift([0.0, 1.0, -6.0], 0x0B1C_A5D1));
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::has_emissive;

    /// The fire, the worklight and the mast lamp are what a ruined holdout
    /// puts out.
    #[test]
    fn it_glows() {
        assert!(has_emissive(&BeachedHulk.build("")));
    }
}
