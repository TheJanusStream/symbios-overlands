//! Airship dock - a Steampunk secondary (#972): an iron stalk that opens into
//! a platform, a spiral stair round its middle, and beside it, moored at the
//! level of the platform, a silk airship with a walnut boat under it and a
//! peacock's tail for rudders. A gangway leads aboard.
//!
//! The root's shape is pinned, for stored worlds name it: see its test.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use crate::catalogue::items::util::{
    bind, bind_walls, block, boss, cuboid_tapered, drum, firm, footing, hoop, id_quat, limb, nest,
    plus, prim, prim_scaled, quat_mul, quat_x, quat_y, quat_z, slab, solid, steady, thrown, turned,
    vane, with_cut,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::making::light::Lamp;
use crate::pds::{Generator, Spin};
use crate::seeded::ThemeArchetype;

use super::coats::Coat;
use super::flora::{bracket, curl, fan, leaves, lily, railing};
use crate::catalogue::items::steampunk::coats::Wrought;
use crate::making::wrought::{P, arc, whip};

pub struct AirshipDock;

impl CatalogueEntry for AirshipDock {
    fn slug(&self) -> &'static str {
        "airship_dock"
    }
    fn name(&self) -> &'static str {
        "Airship Dock"
    }
    fn description(&self) -> &'static str {
        "Iron stalk with a spiral stair and a platform, a silk airship with a peacock tail moored."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn serves(&self) -> Option<crate::catalogue::Craft> {
        Some(crate::catalogue::Craft::Airship)
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Steampunk]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::STEAM_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 8.0,
            min_spawn_dist: 44.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The top of the root, and of the platform: a stair of equal risers between.
const FOOT: f32 = 0.6;
const DECK: f32 = 7.0;
const STEPS: usize = 20;
/// The platform's half, and half of the well the stair comes up through.
const HALF: f32 = 2.35;
const WELL: f32 = 1.28;
/// The envelope's middle, its radius and half its length.
const SHIP: [f32; 3] = [0.0, 11.15, -4.35];
const GIRTH: f32 = 2.15;
const LONG: f32 = 6.9;
/// The boat's rim over the deck.
const RIM: f32 = 0.78;

fn build_tree() -> Generator {
    let base = prim(
        solid(cuboid_tapered([3.2, 0.6, 3.2], 0.0, Coat::Oxblood.into())),
        [0.0, 0.3, 0.0],
        id_quat(),
    );
    let mut parts = vec![
        footing(4.9, 4.9, [0.0; 2], 8.0),
        firm(slab([5.0, 0.26, 5.0], [0.0, 0.13, 0.0], Coat::Stone)),
        // So thick that the red under it stays hidden where a worn world
        // leans it.
        slab([3.30, 0.16, 3.30], [0.0, 0.60, 0.0], Coat::Ivory),
        firm(slab([1.7, 0.42, 0.42], [0.0, 0.21, -1.80], Coat::Stone)),
    ];
    parts.extend(tower());
    parts.extend(platform());
    parts.extend(envelope());
    parts.extend(boat());
    nest(base, bind(parts))
}

/// The four legs, what is woven between them, and the stair.
fn tower() -> Vec<Generator> {
    let mut parts = Vec::new();
    for i in 0..4 {
        let turn = quat_y(FRAC_PI_4 + i as f32 * FRAC_PI_2);
        let at = |out: f32, y: f32, thick: f32| {
            let [x, y, z] = turned(turn, [out, y, 0.0]);
            [x, y, z, thick]
        };
        parts.push(firm(limb(
            &[
                at(2.75, 0.22, 0.17),
                at(2.30, 1.1, 0.135),
                at(1.98, 2.6, 0.120),
                at(1.85, 4.3, 0.110),
                at(1.98, 5.6, 0.105),
                at(2.42, 6.5, 0.095),
                at(3.10, 6.84, 0.080),
            ],
            [8, 3],
            Coat::Iron,
        )));
        let mut iron = Wrought::new();
        iron.drum(Coat::Iron, [0.30, 0.12], [2.76, 0.30, 0.0], id_quat(), 0.2);
        for (out, y) in [(2.02, 2.35), (1.85, 4.3)] {
            iron.drum(Coat::Brass, [0.165, 0.09], [out, y, 0.0], id_quat(), 0.0);
        }
        let shoot = whip([1.92, 5.2], 1.0, 1.7, [0.2, -6.2, 2.4], 10);
        iron.strap(Coat::Iron, &shoot, [0.075, 0.04], 0.07, 0.0);
        parts.push(iron.part([0.0; 3], turn));
        parts.push(
            leaves(Coat::Iron, 0.15, 0.60, 5, 0.2).part(turned(turn, [2.72, 0.28, 0.0]), turn),
        );
    }
    // Between two legs: an arch over the ground, and stems that cross.
    let mut side = Wrought::new();
    let arch: Vec<P> = arc([0.0, 0.0], 1.64, [0.10, PI - 0.10], 11)
        .into_iter()
        .map(|[x, y]| [x, 0.75 + 0.87 * y])
        .collect();
    side.strap(Coat::Iron, &arch, [0.085; 2], 0.075, -1.62);
    let climb = whip([1.32, 2.6], FRAC_PI_2 + 0.42, 3.1, [-0.5, 4.8, 3.2], 12);
    let mut stem = Wrought::new();
    stem.strap(Coat::Iron, &climb, [0.065, 0.035], 0.06, 0.0);
    side.pair(&stem, [0.0, 0.0, -1.36]);
    for (y, half) in [(2.62, 1.40), (4.35, 1.30)] {
        side.block(Coat::Iron, [2.0 * half, 0.09, 0.09], [0.0, y, -half]);
    }
    side.set(&fan(0.62, 5, 1.2, 0.0), [0.0, 2.68, -1.42], id_quat());
    for i in 0..4 {
        // Every other side a hair lower, where their beams lap.
        let y = -0.005 * (i % 2) as f32;
        parts.push(side.part([0.0, y, 0.0], quat_y(i as f32 * FRAC_PI_2)));
    }
    // The newel, which goes on up as a mast, and the steps round it.
    parts.push(firm(drum(
        0.13,
        DECK + 5.6,
        10,
        [0.0, FOOT + (DECK + 5.6) / 2.0, 0.0],
        Coat::Iron,
    )));
    let rise = (DECK - FOOT) / STEPS as f32;
    let mut steps = Vec::new();
    let mut rail = Wrought::new();
    for i in 0..STEPS {
        // The last one meets the platform on its back side.
        let turn = quat_y(FRAC_PI_2 * 3.0 + TAU / 10.0 * (STEPS - 1 - i) as f32);
        let top = FOOT + rise * (i + 1) as f32;
        let middle = turned(turn, [0.70, top - 0.05, 0.0]);
        let mut step = firm(block([1.18, 0.10, 0.62], middle, Coat::Walnut));
        step.transform.rotation = turn;
        steps.push(step);
        let foot = turned(turn, [1.24, top - 0.06, 0.0]);
        if i + 1 < STEPS {
            rail.rod(Coat::Iron, foot, plus(foot, [0.0, 0.98, 0.0]), 0.018, 0.0);
            let next = turned(quat_y(-TAU / 10.0), foot);
            if i + 2 < STEPS {
                rail.rod(
                    Coat::Brass,
                    plus(foot, [0.0, 0.98, 0.0]),
                    plus(next, [0.0, 0.98 + rise, 0.0]),
                    0.032,
                    0.0,
                );
            }
        }
    }
    parts.extend(bind_walls(steps));
    parts.push(rail.here());
    parts
}

/// The platform, its rails, the lilies at its corners, the mast's head.
fn platform() -> Vec<Generator> {
    let mut parts = Vec::new();
    let wide = HALF - WELL;
    let mid = (HALF + WELL) / 2.0;
    let mut floor = Vec::new();
    for side in [-1.0, 1.0] {
        floor.push(firm(slab(
            [2.0 * HALF, 0.16, wide],
            [0.0, DECK - 0.08, side * mid],
            Coat::Boards(0.14),
        )));
        floor.push(firm(slab(
            [wide, 0.16, 2.0 * WELL],
            [side * mid, DECK - 0.08, 0.0],
            Coat::Boards(0.14),
        )));
        floor.push(slab(
            [2.0 * HALF + 0.14, 0.24, 0.10],
            [0.0, DECK - 0.13, side * (HALF + 0.03)],
            Coat::Iron,
        ));
        floor.push(slab(
            [0.10, 0.24, 2.0 * HALF],
            [side * (HALF + 0.03), DECK - 0.136, 0.0],
            Coat::Iron,
        ));
    }
    parts.extend(bind_walls(floor));
    // A valance of scallops under the edge, and rails over it.
    let mut scallop = Wrought::new();
    let half = HALF / 5.0;
    let mut tongue = arc([0.0, -0.16], half * 0.94, [0.0, -PI], 7);
    tongue.extend([[-half * 0.94, 0.0], [half * 0.94, 0.0]]);
    for i in 0..5 {
        let coat = [Coat::Brass, Coat::Garnet][i % 2];
        scallop.sheet_turned(
            coat,
            &tongue,
            [half * (2.0 * i as f32 - 4.0), 0.0, 0.0],
            id_quat(),
        );
    }
    let rail = railing(2.0 * HALF - 0.1, 1.02);
    let short = railing(HALF - 0.75, 1.02);
    for i in 0..4 {
        let turn = quat_y(i as f32 * FRAC_PI_2);
        let edge = turned(turn, [0.0, DECK - 0.22, -HALF - 0.10]);
        parts.push(scallop.part(edge, turn));
        if i > 0 {
            parts.push(rail.part(turned(turn, [0.0, DECK, -HALF + 0.02]), turn));
        }
        let turn = quat_y(FRAC_PI_4 + i as f32 * FRAC_PI_2);
        let foot = turned(turn, [HALF * 1.414 - 0.06, DECK, 0.0]);
        let mut post = Wrought::new();
        post.rod(Coat::Iron, [0.0; 3], [0.0, 1.65, 0.0], 0.055, 0.25);
        let bow = [
            [0.0, 1.60, 0.0, 0.040],
            [0.05, 1.98, 0.0, 0.036],
            [0.24, 2.20, 0.0, 0.032],
            [0.44, 2.14, 0.0, 0.028],
            [0.48, 1.99, 0.0, 0.024],
        ];
        post.cane(Coat::Iron, &bow);
        post.set(
            &curl(Coat::Iron, 0.40, 0.026),
            [-0.01, 1.30, 0.0],
            quat_y(PI),
        );
        parts.push(post.part(foot, turn));
        let neck = plus(foot, turned(turn, [0.48, 2.0, 0.0]));
        let lamp = (i == 1 || i == 2).then_some(Lamp::Bulb { over: 1.6 });
        parts.extend(lily(neck, 0.42, Coat::Amber, lamp));
    }
    for side in [-1.0, 1.0] {
        let at = [side * (HALF + 0.70) / 2.0, DECK, -HALF + 0.02];
        parts.push(short.part(at, id_quat()));
    }
    // The well's own rail, open where the last step lands.
    let inner = railing(2.0 * WELL + 0.1, 0.95);
    for i in [1, 3] {
        let turn = quat_y(i as f32 * FRAC_PI_2);
        // Its rails end a hair under the third one's.
        parts.push(inner.part(turned(turn, [0.0, DECK - 0.006, -WELL - 0.05]), turn));
    }
    parts.push(inner.part([0.0, DECK, -WELL - 0.05], id_quat()));
    // The gangway, over the gap to the boat.
    let [from, to] = [-HALF + 0.05, SHIP[2] + 0.62];
    let long = from - to;
    parts.push(firm(slab(
        [1.10, 0.10, long],
        [0.0, DECK - 0.045, (from + to) / 2.0],
        Coat::Walnut,
    )));
    let hand = railing(long - 0.35, 0.95);
    for side in [-1.0, 1.0] {
        let at = [side * 0.55, DECK, (from + to) / 2.0 + 0.10];
        parts.push(hand.part(at, quat_y(FRAC_PI_2)));
    }
    // The mast's head: a fan over a gallery of leaves, the beacon, a pennant.
    let top = FOOT + DECK + 5.6;
    parts.push(leaves(Coat::Brass, 0.13, 0.62, 6, 0.0).part([0.0, top - 0.9, 0.0], id_quat()));
    parts.push(fan(1.05, 7, FRAC_PI_2, 0.0).part([0.0, top - 0.35, 0.0], id_quat()));
    parts.push(boss(
        [0.17, 0.24, 0.17],
        [8, 10],
        [0.0, top + 0.92, 0.0],
        Coat::Lamp,
    ));
    let mut flag = Wrought::new();
    flag.sheet(
        Coat::RedSilk,
        &[
            [0.0, 0.0],
            [0.0, 0.42],
            [1.0, 0.30],
            [1.7, 0.34],
            [1.35, 0.21],
            [1.7, 0.06],
            [1.0, 0.10],
        ],
        0.0,
    );
    flag.rod(Coat::Brass, [0.0, -0.9, 0.0], [0.0, 0.55, 0.0], 0.022, 0.0);
    let mut flag = flag.part([0.0, top + 2.0, 0.0], id_quat());
    flag.spin = Some(Spin::about([0.0, 1.0, 0.0], vane([1.0, 0.0, 0.0])));
    parts.push(flag);
    parts
}

/// The envelope's radius along its length, nose first.
const HULL: [[f32; 2]; 12] = [
    [0.0, -1.0],
    [0.16, -0.985],
    [0.42, -0.92],
    [0.68, -0.80],
    [0.88, -0.62],
    [0.985, -0.38],
    [1.0, -0.12],
    [0.955, 0.16],
    [0.83, 0.42],
    [0.62, 0.66],
    [0.34, 0.87],
    [0.10, 1.0],
];

/// The envelope's radius at `x` from its middle.
fn girth(x: f32) -> f32 {
    let t = x / LONG;
    let on = HULL.windows(2).find(|w| t <= w[1][1]);
    let [[a, low], [b, high]] = on.map_or([HULL[10], HULL[11]], |w| [w[0], w[1]]);
    GIRTH * (a + (b - a) * (t - low) / (high - low))
}

/// The silk, its gores, its net and its tail. The nose points to -X.
fn envelope() -> Vec<Generator> {
    // Turned about Y and laid along X, its foot at the nose.
    let along = quat_z(-FRAC_PI_2);
    let nose = plus(SHIP, [-LONG, 0.0, 0.0]);
    let skin = |out: f32| -> Vec<(f32, f32)> {
        HULL.iter()
            .map(|[r, t]| {
                // Clear of what is under it at both tips too.
                let far = r * GIRTH + out * (r / 0.3).clamp(0.2, 1.0);
                (far, (t + 1.0) * LONG + out * 0.5 * t.powi(5))
            })
            .collect()
    };
    let laid = |outline: &[(f32, f32)], coat: Coat, spun: f32| {
        let mut part = thrown(outline, 24, nose, coat);
        part.transform.rotation = quat_mul(along, quat_y(spun));
        part
    };
    let mut parts = vec![laid(&skin(0.0), Coat::Silk, 0.0)];
    for i in 0..6 {
        let mut gore = laid(&skin(0.030), Coat::RedSilk, TAU * (i as f32 - 0.25) / 6.0);
        gore.kind = with_cut(gore.kind, [0.0, 1.0 / 12.0], [0.0, 1.0], 0.0);
        parts.push(gore);
    }
    for x in [-4.6, -2.4, 0.0, 2.4, 4.5] {
        let mut band = hoop([girth(x) + 0.035, 0.030], [5, 28], [0.0; 3], Coat::Brass);
        band.transform.rotation = along;
        band.transform.translation = crate::pds::Fp3(plus(SHIP, [x, 0.0, 0.0]));
        parts.push(band);
    }
    // The nose's cap and its ring.
    let cap = [
        (0.0, 0.0),
        (0.05, 0.02),
        (0.07, 0.42),
        (0.20, 0.52),
        (0.52, 0.62),
        (0.95, 0.90),
        (0.98, 0.93),
    ];
    let mut cap = thrown(&cap, 16, plus(nose, [-0.52, 0.0, 0.0]), Coat::Brass);
    cap.transform.rotation = along;
    parts.push(cap);
    // Rudders: a feathered fan up and down, and one to each side.
    let tail = plus(SHIP, [LONG * 0.72, 0.0, 0.0]);
    let feathers = fan(2.35, 5, 0.62, 0.0);
    for i in 0..4 {
        let round = quat_x(i as f32 * FRAC_PI_2);
        let turn = quat_mul(round, quat_z(-0.62));
        let from = turned(round, [0.0, 0.35, 0.0]);
        parts.push(feathers.part(plus(tail, from), turn));
    }
    // The net: ropes from the hoops down to the boat's rim.
    let mut net = Wrought::new();
    let rim = DECK + RIM - 0.02;
    for (i, x) in [-4.6, -3.5, -2.4, -1.2, 0.0, 1.2, 2.4, 3.5, 4.5]
        .into_iter()
        .enumerate()
    {
        let r = girth(x) + 0.02;
        for side in [-1.0, 1.0] {
            let from = [x, SHIP[1] - r * 0.50, SHIP[2] + side * r * 0.866];
            for to in [x * 0.50 - 0.14, x * 0.50 + 0.14] {
                if i % 2 == 0 || to.abs() < 2.2 {
                    let deep = 0.80 * (1.0 - (to / 2.75).powi(2)).max(0.05).sqrt();
                    net.rod(
                        Coat::Rope,
                        from,
                        [to, rim, SHIP[2] + side * deep],
                        0.011,
                        0.0,
                    );
                }
            }
        }
    }
    // Moored to the mast.
    let mast = FOOT + DECK + 5.6;
    for (x, y) in [(-4.6, 0.4), (4.5, 0.2)] {
        let r = girth(x);
        net.rod(
            Coat::Rope,
            [x, SHIP[1] + y, SHIP[2] + (r * r - y * y).sqrt()],
            [0.0, mast - 1.1, 0.0],
            0.018,
            0.0,
        );
    }
    parts.push(net.here());
    parts
}

/// The boat: an open walnut hull with brass along its rim, a deck to stand
/// on, its engine and its screw.
fn boat() -> Vec<Generator> {
    let [cx, _, cz] = SHIP;
    let keel = DECK - 0.72;
    let bowl = [
        (0.0, 0.0),
        (0.30, 0.02),
        (0.62, 0.22),
        (0.84, 0.62),
        (0.93, 1.05),
        (1.0, 1.50),
        (0.95, 1.50),
        (0.86, 1.05),
        (0.74, 0.74),
        (0.0, 0.70),
    ];
    // As long as it is, and as wide.
    let plan = [2.75, 1.0, 0.86];
    let hull = prim_scaled(
        crate::catalogue::items::util::lathe(&bowl, 24, true, Coat::Boards(0.10).into()),
        [cx, keel, cz],
        id_quat(),
        plan,
    );
    let mut parts = vec![hull];
    let mut rim = hoop([0.985, 0.040], [6, 28], [cx, keel + 1.50, cz], Coat::Brass);
    rim.transform.scale = crate::pds::Fp3(plan);
    parts.push(rim);
    // What carries a visitor, and keeps them aboard.
    parts.push(firm(slab(
        [3.9, 0.12, 1.16],
        [cx, DECK - 0.05, cz],
        Coat::Walnut,
    )));
    let mut sides = Vec::new();
    sides.push(firm(slab(
        [3.7, 0.50, 0.08],
        [cx, DECK + 0.25, cz - 0.62],
        Coat::Walnut,
    )));
    for x in [-1.32, 1.32] {
        sides.push(firm(slab(
            [1.42, 0.50, 0.08],
            [cx + x, DECK + 0.25, cz + 0.62],
            Coat::Walnut,
        )));
    }
    parts.extend(bind_walls(sides));
    let mut trim = Wrought::new();
    for side in [-1.0, 1.0] {
        trim.set(
            &curl(Coat::Brass, 1.15, 0.060),
            [cx + side * 2.58, DECK + 0.62, cz],
            quat_mul(quat_y(if side > 0.0 { 0.0 } else { PI }), quat_z(-0.50)),
        );
    }
    // The tiller, and a bench.
    trim.block(
        Coat::Walnut,
        [0.42, 0.08, 1.0],
        [cx - 1.62, DECK + 0.42, cz],
    );
    trim.block(
        Coat::Walnut,
        [0.08, 0.40, 0.90],
        [cx - 1.62, DECK + 0.20, cz],
    );
    parts.push(trim.here());
    // The boiler and its little stack; the screw behind on its shaft.
    let boiler = [cx + 1.42, DECK + 0.52, cz];
    let mut copper = drum(0.33, 0.88, 14, boiler, Coat::Copper);
    copper.transform.rotation = quat_z(FRAC_PI_2);
    parts.push(copper);
    let mut works = Wrought::new();
    let across = quat_z(FRAC_PI_2);
    for x in [-0.36, 0.0, 0.36] {
        works.drum(
            Coat::Brass,
            [0.35, 0.05],
            plus(boiler, [x, 0.0, 0.0]),
            across,
            0.0,
        );
    }
    works.cane(
        Coat::Brass,
        &[
            [boiler[0] + 0.10, boiler[1] + 0.28, cz, 0.075],
            [boiler[0] + 0.12, boiler[1] + 0.66, cz, 0.065],
            [boiler[0] + 0.42, boiler[1] + 0.86, cz, 0.065],
            [boiler[0] + 0.78, boiler[1] + 0.84, cz, 0.085],
        ],
    );
    let screw = [cx + 3.30, DECK + 0.30, cz];
    works.rod(
        Coat::Steel,
        plus(boiler, [0.4, -0.12, 0.0]),
        screw,
        0.045,
        0.0,
    );
    works.set(
        &bracket(Coat::Iron, 0.55, 0.62, 0.05),
        [cx + 2.52, DECK + 0.22, cz],
        id_quat(),
    );
    parts.push(works.here());
    let mut blade = Wrought::new();
    blade.sheet_turned(
        Coat::Brass,
        &[
            [-0.05, 0.0],
            [0.07, 0.0],
            [0.20, 0.42],
            [0.21, 0.80],
            [0.06, 1.08],
            [-0.10, 0.86],
            [-0.13, 0.45],
        ],
        [0.0; 3],
        quat_y(0.62),
    );
    blade.rod(Coat::Copper, [0.0; 3], [0.0, 0.72, 0.0], 0.026, 0.6);
    let mut blades = Wrought::new();
    for i in 0..4 {
        blades.set(&blade, [0.0; 3], quat_z(i as f32 * FRAC_PI_2));
    }
    blades.coin(Coat::Brass, [0.13, 0.26], [0.0; 3]);
    let mut screw = blades.part(screw, quat_y(FRAC_PI_2));
    screw.spin = Some(Spin::about([0.0, 0.0, 1.0], steady(60.0)));
    parts.push(screw);
    // Sandbags over the side, and a lantern at the bow.
    let mut bags = Wrought::new();
    for x in [-1.5, -0.95, 0.95, 1.5] {
        let deep = 0.86 * (1.0 - (x / 2.75f32).powi(2)).sqrt() + 0.08;
        bags.drum(
            Coat::Canvas,
            [0.12, 0.30],
            [cx + x, DECK + 0.42, cz - deep],
            quat_x(PI),
            0.35,
        );
        bags.rod(
            Coat::Rope,
            [cx + x, DECK + 0.56, cz - deep],
            [cx + x, DECK + RIM, cz - deep + 0.03],
            0.014,
            0.0,
        );
    }
    parts.push(bags.here());
    parts.extend(lily([cx - 3.05, DECK + 1.02, cz], 0.44, Coat::Amber, None));
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The dock's root keeps the shape it had, for a stored world finds it by
    /// that.
    #[test]
    fn the_root_keeps_its_shape() {
        let root = AirshipDock.build("");
        let crate::pds::GeneratorKind::Cuboid { size, .. } = &root.kind else {
            panic!("the root is a box");
        };
        assert_eq!(size.0, [3.2, 0.6, 3.2]);
        assert_eq!(root.transform.translation.0, [0.0, 0.3, 0.0]);
    }
}
