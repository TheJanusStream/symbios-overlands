//! Bell Tower - a thin campanile that stands alone: a door, one lancet over
//! another, a pale dial whose hands stand at three to midnight, and over it
//! an open lantern stage where the bell hangs and stirs in the wind. The lead
//! spire has settled out of true.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, battered, drum, firm, footing, id_quat, nest, quat_mul, quat_x, quat_y, quat_z, slab,
    thrown, turned, turning, windblown, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::haunts::{ivy, lantern, raven, spout};
use super::ironwork::cross;
use super::stonework::{Portal, Window, arcade, door_leaf, face, parapet, pinnacle, spire};
use super::tracery::{Arch, P, Tracery, moved, ring};

/// The floor inside, half the shaft's width, and the heads of its stages.
const FLOOR: f32 = 0.55;
const H: f32 = 1.32;
const FIRST: f32 = 4.2;
const SECOND: f32 = 8.9;
const BELFRY: f32 = 12.3;
/// The axle the bell hangs from.
const AXLE: f32 = 11.35;

pub struct BellTower;

impl CatalogueEntry for BellTower {
    fn slug(&self) -> &'static str {
        "bell_tower"
    }
    fn name(&self) -> &'static str {
        "Bell Tower"
    }
    fn description(&self) -> &'static str {
        "Thin stone campanile: a pale dial, an open stage where the bronze bell stirs in the wind, a crooked lead spire."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// High ground, as its kind is built on (#1783).
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::GothicHorror]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::GOTHIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 42.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The dial: a pale round of glass with twelve strokes and two hands.
fn dial() -> Tracery {
    const R: f32 = 0.70;
    let mut t = Tracery::new();
    t.plate(Coat::Moon, &ring([0.0; 2], R, 20), -0.03);
    t.roll(Coat::Trim, &ring([0.0; 2], R, 20), 0.13, -0.05, true);
    t.bars(
        Coat::Iron,
        &ring([0.0; 2], R * 0.52, 12),
        [0.02, 0.02],
        -0.045,
        true,
    );
    let mut stroke = Tracery::new();
    stroke.block(Coat::Iron, [0.045, 0.17, 0.02], [0.0, R * 0.74, -0.045]);
    let stroke = t.motif(stroke);
    for k in 0..12 {
        t.set(stroke, [0.0; 3], quat_z(k as f32 * PI / 6.0));
    }
    for (long, w, z, minutes) in [
        (0.36, 0.075, -0.066, 57.0 / 5.0),
        (0.56, 0.052, -0.082, 57.0),
    ] {
        let whole = if minutes > 12.0 { 60.0 } else { 12.0 };
        let mut hand = Tracery::new();
        let blade: Vec<P> = vec![
            [-w * 0.3, -0.12],
            [w * 0.3, -0.12],
            [w * 0.5, long * 0.62],
            [0.0, long],
            [-w * 0.5, long * 0.62],
        ];
        hand.plate(Coat::Iron, &blade, z);
        // Past twelve is toward -X on a face that looks at -Z.
        t.add(hand, [0.0; 3], quat_z(minutes / whole * 2.0 * PI));
    }
    t
}

/// The shaft up to the belfry's floor.
fn shaft() -> Tracery {
    let mut t = Tracery::new();
    t.solid(
        Coat::Dark,
        [2.0 * H - 0.9, SECOND, 2.0 * H - 0.9],
        [0.0, SECOND / 2.0, 0.0],
    );
    let portal = Portal {
        arch: Arch {
            half: 0.80,
            spring: 1.45,
            sharp: 1.1,
        },
        steps: 2,
        inward: 0.13,
        back: 0.16,
    };
    let (mouth, deep) = portal.mouth();
    let mut front = Tracery::new();
    let wall = [[-H, FLOOR], [H, FLOOR], [H, FIRST], [-H, FIRST]];
    let sill = [0.0, FLOOR];
    front.pierced(
        Coat::Stone,
        &wall,
        &[moved(&portal.arch.opening(0.012, 6), sill)],
        0.0,
    );
    front.add(portal.orders(), [0.0, FLOOR, 0.0], id_quat());
    for e in [-1.0, 1.0] {
        front.add(
            door_leaf(mouth, -e),
            [e * mouth.half, FLOOR, deep + 0.05],
            id_quat(),
        );
    }
    t.add(front, [0.0, 0.0, -H], id_quat());
    let low = Window {
        arch: Arch {
            half: 0.30,
            spring: 3.0,
            sharp: 1.25,
        },
        sill: 1.7,
        lights: 1,
        deep: 0.18,
        glass: Some([Coat::Cobalt, Coat::Ruby]),
    };
    let low = t.motif(face(H, [FLOOR, FIRST], &[(0.0, low)]));
    let high = Window {
        arch: Arch {
            half: 0.30,
            spring: 5.95,
            sharp: 1.25,
        },
        sill: 4.75,
        lights: 1,
        deep: 0.18,
        glass: Some([Coat::Ruby, Coat::Amber]),
    };
    let mut stage = face(H, [FIRST, SECOND], &[(-0.47, high), (0.47, high)]);
    stage.add(dial(), [0.0, 7.62, 0.0], id_quat());
    stage.block(Coat::Trim, [2.0 * H + 0.12, 0.17, 0.26], [0.0, FIRST, 0.02]);
    stage.add(
        arcade(2.0 * H - 0.5, 6, 0.30),
        [0.0, SECOND - 0.32, 0.0],
        id_quat(),
    );
    stage.block(
        Coat::Trim,
        [2.0 * H + 0.30, 0.20, 0.36],
        [0.0, SECOND + 0.06, 0.02],
    );
    let stage = t.motif(stage);
    for k in 0..4 {
        let turn = quat_y(k as f32 * FRAC_PI_2);
        let at = turned(turn, [0.0, 0.0, -H]);
        if k > 0 {
            t.set(low, at, turn);
        }
        t.set(stage, at, turn);
    }
    // The corners: piers that come in twice on their way up.
    let mut pier = Tracery::new();
    for (foot, top, w) in [(0.0, 3.6, 0.72), (3.6, 7.2, 0.58), (7.2, SECOND, 0.46)] {
        pier.block(
            Coat::Stone,
            [w, top - foot, w],
            [0.0, (top + foot) / 2.0, 0.0],
        );
        if top < SECOND {
            pier.spike(
                Coat::Trim,
                [w + 0.10, 0.30, w + 0.10],
                [0.0, top - 0.05, 0.0],
                id_quat(),
                0.38,
            );
        }
    }
    pier.block(Coat::Trim, [0.84, 0.20, 0.84], [0.0, FLOOR + 0.35, 0.0]);
    let pier = t.motif(pier);
    for [x, z] in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
        t.set(pier, [x * (H - 0.06), 0.0, z * (H - 0.06)], id_quat());
    }
    t
}

/// The open stage, its parapet and the spire.
fn head() -> Tracery {
    let mut t = Tracery::new();
    t.solid(
        Coat::Flags,
        [2.0 * H + 0.1, 0.26, 2.0 * H + 0.1],
        [0.0, SECOND + 0.07, 0.0],
    );
    let arch = Arch {
        half: 0.80,
        spring: SECOND + 1.75,
        sharp: 1.1,
    };
    let mut side = Tracery::new();
    let foot = SECOND + 0.18;
    let wall = [[-H, foot], [H, foot], [H, BELFRY], [-H, BELFRY]];
    let hole = arch.opening(SECOND + 0.62, 6);
    side.wall(Coat::Stone, &wall, &[hole], [0.0, 0.30]);
    side.roll(Coat::Trim, &arch.inset(-0.05).head(6), 0.10, 0.0, false);
    side.block(Coat::Trim, [1.86, 0.12, 0.42], [0.0, SECOND + 0.60, 0.13]);
    // Cusps in the arch's head.
    let edge = arch.inset(0.03);
    let mut cusps = Tracery::new();
    let foils = super::tracery::foil([0.0, arch.spring + 0.42], 0.80, 3, 4, FRAC_PI_2);
    cusps.bars(Coat::Trim, &foils, [0.07, 0.10], 0.14, true);
    cusps.bars(Coat::Trim, &edge.head(5), [0.07, 0.12], 0.14, false);
    side.add(cusps, [0.0; 3], id_quat());
    side.add(
        arcade(2.0 * H - 0.3, 6, 0.26),
        [0.0, BELFRY - 0.28, 0.0],
        id_quat(),
    );
    side.block(
        Coat::Trim,
        [2.0 * H + 0.26, 0.18, 0.34],
        [0.0, BELFRY + 0.05, 0.02],
    );
    side.add(
        parapet(2.0 * H - 0.36, 4, 0.52),
        [0.0, BELFRY + 0.12, -0.04],
        id_quat(),
    );
    let side = t.motif(side);
    let corner = t.motif(pinnacle(0.44, 2.7));
    for k in 0..4 {
        let turn = quat_y(k as f32 * FRAC_PI_2);
        t.set(side, turned(turn, [0.0, 0.0, -H]), turn);
        let at = turned(turn, [-H + 0.06, 0.0, -H + 0.06]);
        t.block(
            Coat::Stone,
            [0.44, BELFRY - foot, 0.44],
            [at[0], (BELFRY + foot) / 2.0, at[2]],
        );
        t.set(corner, [at[0], BELFRY + 0.10, at[2]], id_quat());
    }
    // The two beams the bell's axle lies on.
    for z in [-0.78, 0.78] {
        t.block(Coat::Oak(0.12), [2.24, 0.16, 0.13], [0.0, AXLE - 0.12, z]);
    }
    t.solid(
        Coat::Lead,
        [2.0 * H - 0.1, 0.20, 2.0 * H - 0.1],
        [0.0, BELFRY + 0.085, 0.0],
    );
    let mut top = Tracery::new();
    top.add(spire(Coat::Lead, 1.80, 5.6, 6), [0.0; 3], id_quat());
    top.add(cross(1.1), [0.0, 5.45, 0.0], quat_y(0.3));
    t.add(
        top,
        [0.0, BELFRY + 0.08, 0.0],
        quat_mul(quat_z(-0.040), quat_x(0.022)),
    );
    t
}

/// The bell on its headstock, which stirs in the wind.
fn bell() -> Generator {
    let hub = slab([0.24, 0.24, 1.34], [0.0, AXLE, 0.0], Coat::Oak(0.12));
    let y = AXLE - 1.12;
    let skin = [
        (0.50, 0.0),
        (0.575, 0.02),
        (0.545, 0.09),
        (0.455, 0.24),
        (0.390, 0.46),
        (0.360, 0.72),
        (0.290, 0.88),
        (0.110, 0.95),
        (0.02, 0.96),
        (0.02, 0.86),
        (0.24, 0.80),
        (0.33, 0.50),
        (0.40, 0.22),
        (0.50, 0.0),
    ];
    let mut parts = vec![
        thrown(&skin, 22, [0.0, y, 0.0], Coat::Bronze),
        drum(0.05, 0.62, 8, [0.0, y + 0.36, 0.0], Coat::Iron),
        thrown(
            &[
                (0.0, 0.0),
                (0.09, 0.05),
                (0.10, 0.11),
                (0.05, 0.20),
                (0.0, 0.22),
            ],
            10,
            [0.0, y - 0.10, 0.0],
            Coat::Iron,
        ),
    ];
    let mut straps = Tracery::new();
    for z in [-0.13, 0.13] {
        straps.block(Coat::Iron, [0.30, 0.44, 0.06], [0.0, AXLE - 0.06, z]);
    }
    straps.block(Coat::Iron, [0.10, 0.10, 1.70], [0.0, AXLE, 0.0]);
    parts.push(straps.at([0.0; 3]));
    turning(hub, [0.0, 0.0, 1.0], windblown(9.0), parts)
}

fn build_tree() -> Generator {
    let plinth = firm(battered(
        [3.75, 0.95, 3.75],
        [0.0, -0.40, 0.0],
        [0.05; 2],
        0.08,
        Coat::Rubble,
    ));
    let mut parts = vec![
        shaft().at([0.0; 3]),
        head().at([0.0; 3]),
        bell(),
        firm(worn(
            [1.9, 0.34, 0.75],
            0.04,
            [0.0, 0.19, -2.10],
            Coat::Flags,
        )),
    ];
    for k in 0..4 {
        let turn = PI / 4.0 + k as f32 * FRAC_PI_2;
        let [x, _, z] = turned(quat_y(turn), [0.0, 0.0, -1.80]);
        parts.extend(spout([x, SECOND + 0.02, z], turn, 0.85));
    }
    // A lantern by the door, one on the belfry's floor under the bell.
    let at = [0.0, 3.15, -H - 0.46];
    parts.extend(lantern(
        at,
        0.62,
        Coat::Candle,
        Some(Lamp::Flame { over: 2.8 }),
    ));
    let mut arm = Tracery::new();
    arm.strut(
        Coat::Iron,
        [0.0, 0.40, 0.50],
        [0.0, 0.40, -0.05],
        [0.035, 0.045],
        0.0,
        0.0,
    );
    arm.strut(
        Coat::Iron,
        [0.0, 0.72, 0.50],
        [0.0, 0.41, 0.04],
        [0.025, 0.025],
        0.0,
        0.0,
    );
    arm.block(Coat::Iron, [0.025, 0.24, 0.025], [0.0, 0.30, 0.0]);
    parts.push(arm.at(at));
    let glim = [0.0, SECOND + 0.385, 0.0];
    parts.extend(lantern(
        glim,
        0.56,
        Coat::Candle,
        Some(Lamp::Flame { over: 1.6 }),
    ));
    let climb: [&[P]; 2] = [
        &[
            [1.45, 0.3],
            [1.30, 1.8],
            [1.50, 3.4],
            [1.20, 4.9],
            [1.35, 6.4],
        ],
        &[[1.30, 2.6], [0.95, 3.7], [0.70, 4.5]],
    ];
    parts.push(ivy(&climb, 0.20, 0.20, 4.2).at([0.0, 0.0, -H - 0.36]));
    parts.extend(raven([-0.35, SECOND + 0.655, -H + 0.02], 0.7, 1.1));
    let mut tower = nest(plinth, parts);
    attach(&mut tower, footing(3.7, 3.7, [0.0, 0.0], 5.0));
    tower.audio = fx::cold_wind();
    tower
}
