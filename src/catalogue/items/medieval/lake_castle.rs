//! Lake castle - a Medieval secondary that stands with its feet in the water:
//! white walls between round towers on battered feet, a square keep whose four
//! turrets carry blue cones of unequal height, a water gate under two hanging
//! banners with a boat moored at its landing stage, and a gatehouse on the
//! land side.
//!
//! The [castle](super::medieval_castle) is a lord's whole household spread
//! over wards and wings; this is one tower and its court, the house of the
//! keeper of a crossing. The settlement turns a shore building's front to the
//! water, so the water gate and the stage are the -Z hero face.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    attach, blob_box, blob_ellipsoid, blob_group, boss, carried, carved, cut_round, drum, firm,
    footing, id_quat, limb, nest, plus, prim, quat_x, quat_y, slab, tipped, tooth, tube, with_cut,
    worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::carpentry::{beam, bracket, lantern};
use super::coats::Coat;
use super::heraldry::{Charge, Gonfalon, shield, weathervane};
use super::stonework::{Tower, flare, hipped, lancet, lucarne, merlons, pointed, spire};

/// Spacing circle the settlement keeps round the castle.
const CLEARANCE: f32 = 14.0;

/// Curtain wall: outer half-extents, thickness and height to its walk.
const CURTAIN: [f32; 2] = [10.0, 8.0];
const WALL_T: f32 = 0.9;
const WALL_TOP: f32 = 4.4;

/// The court's paving, a little above the footing's reveal.
const COURT: f32 = 0.30;

/// The keep: its middle on Z, half its side, and its plate.
const KEEP_Z: f32 = 1.9;
const KEEP: f32 = 4.0;
const KEEP_TOP: f32 = 11.4;

/// The water gate: half its clear width, and the springing of its arch.
const GATE: f32 = 1.55;
const SPRING: f32 = 2.05;

/// The landing stage: half its width, its far end, and its deck's top.
const STAGE_HALF: f32 = 3.2;
const STAGE_END: f32 = -13.8;
const DECK_TOP: f32 = 0.42;

pub struct LakeCastle;

impl CatalogueEntry for LakeCastle {
    fn slug(&self) -> &'static str {
        "lake_castle"
    }
    fn name(&self) -> &'static str {
        "Lake Castle"
    }
    fn description(&self) -> &'static str {
        "White towers under blue cones rise from the water, a boat moored at the water gate."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Medieval]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MEDIEVAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 40.0,
        }
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// A water castle belongs where the land meets the lake.
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Shore
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A round arch through a wall on the X axis at `z`, `half` wide, springing
/// at `spring`: two dressed jambs and a ring of dressed stone.
fn arch(z: f32, half: f32, spring: f32, deep: f32) -> Vec<Generator> {
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.34, spring - COURT + 0.12, deep],
            [e * (half + 0.17), (spring + COURT - 0.08) / 2.0, z],
            Coat::Ashlar,
        ));
    }
    let ring = with_cut(
        tube(half + 0.36, half, deep + 0.03, 40, Coat::Dressing.into()),
        [0.0, 0.5],
        [0.0, 1.0],
        0.0,
    );
    parts.push(prim(ring, [0.0, spring, z], quat_x(-FRAC_PI_2)));
    parts
}

/// The curtain: white walls between four round towers, open at both gates.
fn curtain() -> Generator {
    let [x, z] = CURTAIN;
    let court = firm(slab(
        [2.0 * x + 0.3, 0.24, 2.0 * z + 0.3],
        [0.0, COURT - 0.12, 0.0],
        Coat::Paving,
    ));
    let mut parts = Vec::new();
    let high = WALL_TOP - 0.05;
    let mid = high / 2.0 + 0.05;
    let wall = |size: [f32; 3], at: [f32; 3]| firm(slab(size, at, Coat::Lime));
    let (ix, iz) = (x - WALL_T / 2.0, z - WALL_T / 2.0);
    for e in [-1.0_f32, 1.0] {
        parts.push(wall([WALL_T, high, 2.0 * z - 0.4], [e * ix, mid, 0.0]));
        parts.push(slab(
            [WALL_T + 0.16, 0.20, 2.0 * z - 0.4],
            [e * ix, WALL_TOP, 0.0],
            Coat::Dressing,
        ));
        parts.extend(carried(
            merlons(5, 2.0 * z - 3.2, [0.0; 3], 0.42),
            [e * (x - 0.24), WALL_TOP + 0.06, 0.0],
            quat_y(FRAC_PI_2),
            1.0,
        ));
        // The front and the back wall, to either side of their gates.
        for (f, half) in [(-1.0_f32, GATE + 0.30), (1.0, 2.0)] {
            let long = x - half - 0.2;
            let cx = e * (half + long / 2.0);
            parts.push(wall([long, high, WALL_T], [cx, mid, f * iz]));
            parts.push(slab(
                [long, 0.20, WALL_T + 0.16],
                [cx, WALL_TOP, f * iz],
                Coat::Dressing,
            ));
            parts.extend(merlons(
                if f < 0.0 { 3 } else { 2 },
                long - 2.0,
                [cx - e * 0.75, WALL_TOP + 0.06, f * (z - 0.24)],
                0.42,
            ));
        }
    }
    // The towers: the two that stand in the lake are the taller.
    for e in [-1.0_f32, 1.0] {
        for f in [-1.0_f32, 1.0] {
            let tower = Tower {
                radius: 1.50,
                tall: match (e > 0.0, f > 0.0) {
                    (_, true) => 6.4,
                    (true, false) => 8.6,
                    (false, false) => 7.6,
                },
                batter: [0.50, 2.0],
                sides: 24,
                coat: Coat::Lime,
            };
            let mut parts_of = tower.shaft();
            parts_of.push(flare(tower.radius, tower.tall - 0.45, 0.42, 24));
            parts_of.extend(spire([0.0, tower.tall + 0.08, 0.0], 2.16, 4.3, 24));
            let out = f * FRAC_PI_2 + if e * f > 0.0 { -0.6 } else { 0.6 };
            if f < 0.0 {
                parts_of.extend(tower.slits(&[(out, 4.4)], [0.18, 1.05]));
            }
            parts.extend(carried(
                parts_of,
                [e * (x - 0.3), 0.0, f * (z - 0.3)],
                id_quat(),
                1.0,
            ));
        }
    }

    // The water gate, its grate drawn up, arms over it, a banner to each
    // side.
    parts.extend(arch(-iz, GATE, SPRING, WALL_T + 0.20));
    parts.push(wall(
        [
            2.0 * GATE + 0.8,
            WALL_TOP + 1.15 - (SPRING + GATE + 0.10),
            WALL_T + 0.02,
        ],
        [0.0, (WALL_TOP + 1.15 + SPRING + GATE + 0.10) / 2.0, -iz],
    ));
    parts.push(slab(
        [2.0 * GATE + 1.0, 0.18, WALL_T + 0.20],
        [0.0, WALL_TOP + 1.20, -iz],
        Coat::Dressing,
    ));
    parts.extend(merlons(
        4,
        2.0 * GATE + 0.9,
        [0.0, WALL_TOP + 1.26, -z + 0.30],
        0.42,
    ));
    for i in 0..4 {
        let px = -1.08 + 0.72 * i as f32;
        let from = SPRING - 0.15;
        let to = SPRING + (GATE * GATE - px * px).sqrt() + 0.05;
        parts.push(slab(
            [0.09, to - from, 0.09],
            [px, (from + to) / 2.0, -iz + 0.1],
            Coat::Iron,
        ));
        parts.push(tipped(
            tooth(0.075, 0.24, 6, [px, from - 0.11, -iz + 0.1], Coat::Iron),
            quat_x(PI),
        ));
    }
    for y in [SPRING + 0.10, SPRING + 0.75] {
        let half = (GATE * GATE - (y - SPRING) * (y - SPRING)).sqrt();
        parts.push(slab(
            [2.0 * half + 0.05, 0.085, 0.07],
            [0.0, y, -iz + 0.1],
            Coat::Iron,
        ));
    }
    parts.extend(shield(
        [0.0, WALL_TOP + 0.42, -z - 0.02],
        1.25,
        Coat::Vermilion,
        (Charge::Lion, Coat::Gold),
    ));
    let banner = Gonfalon {
        wide: 1.05,
        tall: 3.1,
        field: Coat::BlueCloth,
        border: Coat::GoldCloth,
        charge: Charge::Lily,
        metal: Coat::Gold,
    };
    for e in [-1.0, 1.0] {
        parts.extend(banner.hung([e * 4.1, WALL_TOP - 0.20, -z - 0.14]));
    }
    nest(court, parts)
}

/// The keep: a white tower under a steep blue roof, a turret on each corner
/// and two tall windows that break through its eaves.
fn keep() -> Generator {
    let h = KEEP;
    let body = firm(slab(
        [2.0 * h, KEEP_TOP - COURT + 0.1, 2.0 * h],
        [0.0, (COURT - 0.1 + KEEP_TOP) / 2.0, KEEP_Z],
        Coat::Lime,
    ));
    let at = |x: f32, y: f32, z: f32| [x, y, KEEP_Z + z];
    let mut parts = vec![firm(worn(
        [2.0 * h + 0.5, 1.3, 2.0 * h + 0.5],
        0.10,
        at(0.0, COURT + 0.6, 0.0),
        Coat::Ashlar,
    ))];
    for y in [4.9, 8.3] {
        parts.push(slab(
            [2.0 * h + 0.18, 0.16, 2.0 * h + 0.18],
            at(0.0, y, 0.0),
            Coat::Dressing,
        ));
    }
    parts.push(slab(
        [2.0 * h + 0.5, 0.30, 2.0 * h + 0.5],
        at(0.0, KEEP_TOP - 0.02, 0.0),
        Coat::Dressing,
    ));
    parts.extend(hipped(
        at(0.0, KEEP_TOP + 0.12, 0.0),
        [2.0 * h + 0.3, 2.0 * h + 0.3],
        6.4,
        2.6,
        Coat::Slate,
    ));
    // Turrets of unequal height; the tallest holds the stair and the vane.
    for (e, f, tall) in [
        (-1.0_f32, -1.0_f32, 13.0_f32),
        (1.0, -1.0, 15.4),
        (-1.0, 1.0, 14.2),
        (1.0, 1.0, 12.6),
    ] {
        let turret = Tower {
            radius: 1.12,
            tall: tall - COURT,
            batter: [0.32, 1.5],
            sides: 20,
            coat: Coat::Lime,
        };
        let mut own = turret.shaft();
        // The keep's own string course is enough down here.
        own.truncate(2);
        let top = turret.tall;
        own.push(flare(1.12, top - 0.55, 0.34, 20));
        let cone = if tall > 15.0 { 5.4 } else { 4.4 };
        own.extend(spire([0.0, top - 0.05, 0.0], 1.68, cone, 20));
        if tall > 15.0 {
            own.push(weathervane([0.0, top + cone + 0.45, 0.0], 1.0));
        }
        let out = f * FRAC_PI_2 + if e * f > 0.0 { -0.7 } else { 0.7 };
        if f < 0.0 {
            own.extend(turret.slits(&[(out, 8.8)], [0.17, 0.95]));
        }
        parts.extend(carried(own, at(e * h, COURT, f * h), id_quat(), 1.0));
    }
    // Windows over the water, and to every other side.
    let front = KEEP_Z - h;
    for x in [-1.35, 1.35] {
        parts.extend(lancet([x, 5.35, front], [0.86, 2.20], Coat::Candlelit));
        parts.extend(lucarne([x, KEEP_TOP - 2.1, front - 0.12], [1.55, 2.9], 2.2));
    }
    // The back has none: the land gate stands before it.
    for turn in [FRAC_PI_2, -FRAC_PI_2] {
        let mut side = lancet([0.0, 5.35, -h], [0.86, 2.20], Coat::Candlelit);
        side.extend(lucarne([0.0, KEEP_TOP - 2.1, -h - 0.12], [1.55, 2.9], 2.2));
        parts.extend(carried(side, [0.0, 0.0, KEEP_Z], quat_y(turn), 1.0));
    }
    // The door to the court, up two steps.
    let sill = [0.0, COURT + 0.36, front - 0.30];
    parts.extend(pointed(
        [2.0, 3.0],
        0.14,
        plus(sill, [0.0, -0.30, 0.05]),
        Coat::Dressing,
    ));
    parts.extend(lancet(
        plus(sill, [0.0, 0.0, -0.03]),
        [1.20, 2.40],
        Coat::Vermilion,
    ));
    for (i, deep) in [1.0_f32, 0.55].into_iter().enumerate() {
        parts.push(firm(slab(
            [2.3 - 0.34 * i as f32, 0.20, deep],
            [
                0.0,
                COURT + 0.08 + 0.17 * i as f32,
                front - 0.20 - deep / 2.0,
            ],
            Coat::Dressing,
        )));
    }
    nest(body, parts)
}

/// The land gate: a chamber under a blue hip over a passage in the back
/// wall.
fn land_gate() -> Generator {
    let z = CURTAIN[1] - WALL_T / 2.0;
    let (half, deep, pass) = (2.2_f32, 3.6_f32, 1.30_f32);
    let cheek = half - pass;
    let side = |e: f32| {
        firm(slab(
            // On down past the footing, for it stands on the bank.
            [cheek, 4.7, deep],
            [e * (pass + cheek / 2.0), 0.95, z],
            Coat::Lime,
        ))
    };
    let mut parts = vec![side(1.0)];
    parts.extend(carried(
        arch(0.0, pass - 0.02, 1.95, 0.30),
        [0.0, 0.0, z + deep / 2.0],
        id_quat(),
        1.0,
    ));
    parts.push(firm(slab(
        [2.0 * half, 3.2, deep],
        [0.0, 4.85, z],
        Coat::Lime,
    )));
    parts.push(slab(
        [2.0 * half + 0.24, 0.20, deep + 0.24],
        [0.0, 3.30, z],
        Coat::Dressing,
    ));
    parts.push(slab(
        [2.0 * half + 0.34, 0.22, deep + 0.34],
        [0.0, 6.40, z],
        Coat::Dressing,
    ));
    parts.extend(hipped(
        [0.0, 6.48, z],
        [2.0 * half + 0.5, deep + 0.5],
        3.5,
        1.7,
        Coat::Slate,
    ));
    let mut face = Vec::new();
    face.extend(lancet([0.0, 3.85, 0.0], [0.90, 1.95], Coat::Candlelit));
    parts.extend(carried(face, [0.0, 0.0, z + deep / 2.0], quat_y(PI), 1.0));
    nest(side(-1.0), parts)
}

/// A keeper's boat at the origin, its stem to the front, floating with its
/// waterline at Y = 0.
fn boat() -> Vec<Generator> {
    let hull = blob_group(
        vec![
            blob_ellipsoid([0.0, 0.10, 0.0], [0.66, 0.46, 2.05], 0.02),
            blob_ellipsoid([0.0, 0.42, -1.55], [0.12, 0.40, 0.50], 0.22),
            blob_ellipsoid([0.0, 0.42, 1.55], [0.12, 0.40, 0.50], 0.22),
            carved(blob_ellipsoid([0.0, 0.26, 0.0], [0.55, 0.42, 1.78], 0.02)),
            carved(blob_box([0.0, 0.92, 0.0], [1.0, 0.50, 1.30], 0.10)),
        ],
        40,
        Coat::Boards(0.14).into(),
    );
    let mut parts = vec![prim(hull, [0.0; 3], id_quat())];
    for z in [-0.62, 0.62] {
        parts.push(slab([1.12, 0.05, 0.26], [0.0, 0.26, z], Coat::Boards(0.13)));
    }
    parts.push(limb(
        &[
            [0.18, 0.31, -1.2, 0.024],
            [0.26, 0.31, 1.15, 0.024],
            [0.27, 0.30, 1.45, 0.06],
        ],
        [6, 2],
        Coat::Withy,
    ));
    parts
}

/// The landing stage: a deck on piles running out from the water gate, a
/// lantern at its end and a boat tied up.
fn landing_stage() -> Generator {
    let near = -CURTAIN[1] + 0.1;
    let long = near - STAGE_END;
    let deck = firm(slab(
        [2.0 * STAGE_HALF, 0.16, long],
        [0.0, DECK_TOP - 0.08, (near + STAGE_END) / 2.0],
        Coat::Upright(0.24),
    ));
    let mut parts = Vec::new();
    for e in [-1.0_f32, 1.0] {
        for (z, over) in [(-11.0_f32, 0.0_f32), (STAGE_END + 0.3, 1.15)] {
            let (top, bottom) = (DECK_TOP - 0.05 + over, -1.4_f32);
            let x = e * (STAGE_HALF - 0.22);
            parts.push(firm(drum(
                0.17,
                top - bottom,
                10,
                [x, (top + bottom) / 2.0, z],
                Coat::Oak,
            )));
            if over > 0.0 {
                parts.push(cut_round(
                    &[
                        (0.0, 0.0),
                        (0.22, 0.0),
                        (0.22, 0.10),
                        (0.03, 0.34),
                        (0.0, 0.34),
                    ],
                    10,
                    [x, top - 0.02, z],
                    Coat::Gold,
                ));
            }
        }
        parts.push(slab(
            [0.18, 0.20, long - 0.1],
            [
                e * (STAGE_HALF - 0.22),
                DECK_TOP - 0.24,
                (near + STAGE_END) / 2.0,
            ],
            Coat::Oak,
        ));
    }
    // The lantern hangs from a tall post at the stage's end.
    let post = [-STAGE_HALF + 0.22, DECK_TOP, -10.3];
    parts.push(firm(beam(
        [post[0], -1.0, post[2]],
        plus(post, [0.0, 3.1, 0.0]),
        [0.15, 0.15],
        Coat::Oak,
    )));
    let arm = plus(post, [0.0, 2.95, 0.0]);
    let tip = plus(arm, [0.62, 0.0, 0.0]);
    parts.extend(bracket(arm, tip));
    parts.extend(lantern(plus(tip, [-0.04, 0.0, 0.0]), 0.14, 2.3));
    // The boat, and the rope that holds it.
    let mooring = [STAGE_HALF - 0.22, DECK_TOP + 0.55, STAGE_END + 0.3];
    parts.extend(carried(
        boat(),
        [STAGE_HALF + 1.15, 0.02, -11.2],
        quat_y(-0.06),
        1.0,
    ));
    parts.push(limb(
        &[
            [mooring[0], mooring[1], mooring[2], 0.026],
            [mooring[0] + 0.55, DECK_TOP + 0.10, -13.35, 0.026],
            [STAGE_HALF + 1.05, 0.62, -13.10, 0.026],
        ],
        [6, 4],
        Coat::Rope,
    ));
    parts.push(boss(
        [0.23, 0.10, 0.23],
        [6, 12],
        [mooring[0], mooring[1] - 0.02, mooring[2]],
        Coat::Rope,
    ));
    nest(deck, parts)
}

fn build_tree() -> Generator {
    let [x, z] = CURTAIN;
    let mut root = footing(2.0 * x + 0.5, 2.0 * z + 0.5, [0.0, 0.0], CLEARANCE);
    attach(&mut root, curtain());
    attach(&mut root, keep());
    attach(&mut root, land_gate());
    attach(&mut root, landing_stage());

    root
}
