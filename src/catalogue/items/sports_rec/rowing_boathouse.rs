//! The rowing boathouse (#972), which leads a club town on its water. Its
//! roof is the swell it looks out on: a white sheet that rolls twice from
//! end to end, the four bands of the Wave along its edge, held by cables
//! from three white masts. Three wide bays open on -Z to the slipway, shells
//! in every colour racked inside, the middle bay shut behind doors with a
//! rower on them. Over the bays the clubroom looks out through a wall of
//! glass, on a balcony with seats like confetti.
//!
//! The boathouse, the slipway with its flagpole and the outside rack each
//! hang off the footing as one nested sub-assembly.

use std::f32::consts::{PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, bind, bind_walls, boss, cushion, drum, firm, footing, id_quat, limb, nest, prim,
    quat_y, railing, slab, solid, strut, wedge,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::bands::Wave;
use super::cloth::{billow, cable, mast};
use super::coats::{BANDS, Coat};
use super::figures::Figure;
use super::kit::{MIXES, SEAT, SEAT_COATS, banner, grammar, tub};

/// Half the boathouse's length (X) and depth (Z).
const HX: f32 = 10.0;
const HZ: f32 = 4.5;
/// The boat hall's lintel underside, the clubroom's floor, the balcony
/// deck's top, and the middle height of the roof.
const BAY_TOP: f32 = 3.6;
const FLOOR: f32 = 4.2;
const DECK_TOP: f32 = 4.45;
const EAVES: f32 = 7.75;
/// How far the roof's swell rises and falls about that.
const ROLL: f32 = 0.62;
/// The balcony's front edge, where its posts stand.
const BALCONY_FRONT: f32 = -7.0;
/// The slipway's front edge, toward the water.
const SLIP_FRONT: f32 = -9.5;
/// Where the outside shell rack stands, off the east end.
const RACK_X: f32 = 11.4;
/// Spacing circle the settlement keeps round the boathouse.
const CLEARANCE: f32 = 13.0;

pub struct RowingBoathouse;

impl CatalogueEntry for RowingBoathouse {
    fn slug(&self) -> &'static str {
        "rowing_boathouse"
    }
    fn name(&self) -> &'static str {
        "Rowing Boathouse"
    }
    fn description(&self) -> &'static str {
        "Boathouse under one long rolling roof, its bays open to the water, bright shells and oars, a balcony."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// Its bays open on the water.
    fn site(&self) -> SitePreference {
        SitePreference::Shore
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SportsRec]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SPORTS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How high the roof's middle line stands over `x`: two swells to its
/// length, and as high at one end as at the other.
fn roof(x: f32) -> f32 {
    EAVES + ROLL * (TAU * (ROOF - x) / ROOF).sin()
}

/// Half the roof's length.
const ROOF: f32 = 10.7;

/// A rowing shell along Z, 8 m or `long`, a stripe down its deck.
fn shell(at: [f32; 3], long: f32, coat: Coat, stripe: Coat) -> Vec<Generator> {
    let [x, y, z] = at;
    vec![
        cushion([0.24, 0.15, long / 2.0], [1.0, 1.0], [10, 20], at, coat),
        cushion(
            [0.10, 0.152, long * 0.47],
            [1.0, 1.0],
            [10, 14],
            [x, y + 0.008, z],
            stripe,
        ),
    ]
}

/// An oar from its handle to its blade.
fn oar(handle: [f32; 3], blade: [f32; 3], coat: Coat) -> Vec<Generator> {
    let run = [0, 1, 2].map(|k| blade[k] - handle[k]);
    let long = run.iter().map(|v| v * v).sum::<f32>().sqrt();
    let at = |t: f32| [0, 1, 2].map(|k| handle[k] + run[k] * t);
    let [a, b, c, d] = [0.0, 1.0 - 0.62 / long, 1.0 - 0.34 / long, 1.0].map(at);
    vec![
        strut(a, b, 0.022, 8, Coat::White.into()),
        limb(
            &[
                [b[0], b[1], b[2], 0.024],
                [c[0], c[1], c[2], 0.085],
                [d[0], d[1], d[2], 0.075],
            ],
            [8, 3],
            coat,
        ),
    ]
}

/// The boat hall's front: four piers, the lintel, the shut middle bay with
/// its rower, a lamp over each bay under the balcony.
fn hall_front(parts: &mut Vec<Generator>) {
    let pier = 1.2;
    let bay = (HX * 2.0 - 4.0 * pier) / 3.0;
    let front = -HZ + 0.15;
    let mut walls = Vec::new();
    for i in 0..4 {
        let x = -HX + pier * 0.5 + i as f32 * (pier + bay);
        walls.push(firm(slab(
            [pier, BAY_TOP, 0.3],
            [x, BAY_TOP * 0.5, front],
            Coat::White,
        )));
        let coat = BANDS[i];
        // A foot in the Wave's colours, and an oar or two that lean there.
        walls.push(slab([pier + 0.05, 0.62, 0.36], [x, 0.49, front], coat));
        for k in 0..2 {
            let lean = x + 0.24 - 0.48 * k as f32;
            parts.extend(oar(
                [lean, 0.17, front - 0.52],
                [lean + 0.10, 3.10, front - 0.215],
                BANDS[(i + k + 1) % 4],
            ));
        }
    }
    walls.push(firm(slab(
        [HX * 2.0 - 0.01, FLOOR - BAY_TOP + 0.02, 0.32],
        [0.0, (BAY_TOP + FLOOR) * 0.5, front],
        Coat::White,
    )));
    let high = BAY_TOP - 0.18;
    let middle = 0.2 + high * 0.5;
    for side in [-1.0, 1.0] {
        walls.push(firm(slab(
            [bay * 0.5 - 0.05, high, 0.1],
            [side * bay * 0.25, middle, front + 0.05],
            Coat::Sky,
        )));
        for y in [0.34, high - 0.1] {
            walls.push(slab(
                [bay * 0.5 - 0.12, 0.14, 0.05],
                [side * bay * 0.25, 0.2 + y, front - 0.012],
                Coat::White,
            ));
        }
        walls.push(slab(
            [0.05, 0.5, 0.07],
            [side * 0.16, 1.55, front - 0.03],
            Coat::Silver,
        ));
    }
    parts.extend(bind_walls(walls));
    parts.push(Figure::Rower.drawn(
        [0.0, 0.62, front - 0.004],
        id_quat(),
        2.7,
        [Coat::White, Coat::Yellow],
    ));
    for i in 0..3 {
        let x = -HX + pier + bay * 0.5 + i as f32 * (pier + bay);
        parts.push(drum(
            0.05,
            0.12,
            8,
            [x, FLOOR - 0.05, -HZ - 0.6],
            Coat::White,
        ));
        parts.push(lit(
            boss(
                [0.19; 3],
                [10, 16],
                [x, FLOOR - 0.24, -HZ - 0.6],
                Coat::Lamp,
            ),
            Lamp::Bulb { over: 4.0 },
        ));
    }
}

/// The racked shells inside: three to each open bay, bows to the water.
fn hall_racks(parts: &mut Vec<Generator>) {
    let hulls = [
        [Coat::Yellow, Coat::White],
        [Coat::White, Coat::Orange],
        [Coat::Leaf, Coat::White],
        [Coat::Orange, Coat::White],
        [Coat::White, Coat::Sky],
        [Coat::Sky, Coat::Yellow],
        [Coat::White, Coat::Leaf],
        [Coat::Deep, Coat::White],
    ];
    let mut k = 0;
    for x in [-7.35, -5.2, 5.2, 7.35] {
        for y in [0.95, 2.05] {
            for z in [-2.4, 2.4] {
                let reach = slab([1.0, 0.07, 0.10], [x, y - 0.17, z], Coat::Silver);
                parts.push(reach);
            }
            let [hull, stripe] = hulls[k];
            parts.extend(shell([x, y, 0.0], 7.2, hull, stripe));
            k += 1;
        }
        for z in [-2.4, 2.4] {
            let post = [x + 0.46, 1.25, z];
            parts.push(slab([0.09, 2.2, 0.09], post, Coat::Silver));
        }
    }
}

/// The clubroom: a wall of glass between white posts under the rolling roof,
/// the balcony on its posts, two rows of seats, a railing.
fn clubroom(parts: &mut Vec<Generator>) {
    let front = -HZ + 0.15;
    let mut walls = Vec::new();
    const BAYS: usize = 10;
    let step = (2.0 * HX - 0.5) / BAYS as f32;
    for i in 0..BAYS {
        let x = HX - 0.25 - step * (i as f32 + 0.5);
        let low = roof(x - step / 2.0).min(roof(x + step / 2.0)).min(roof(x)) + 0.05;
        // A door in every fourth bay goes down to the deck.
        let sill = if i % 4 == 1 {
            DECK_TOP
        } else {
            DECK_TOP + 0.55
        };
        parts.push(firm(slab(
            [step - 0.05, low - sill, 0.14],
            [x, (low + sill) / 2.0, front],
            Coat::Room,
        )));
        walls.push(slab(
            [step - 0.05, 0.07, 0.22],
            [x, DECK_TOP + 2.05, front - 0.01],
            Coat::White,
        ));
        if sill > DECK_TOP {
            walls.push(firm(slab(
                [step - 0.01, sill - FLOOR, 0.28],
                [x, (sill + FLOOR) / 2.0, front],
                BANDS[(i / 2) % 4],
            )));
        }
        // The same behind, higher and narrower.
        walls.push(firm(slab(
            [
                step + 0.01,
                low - FLOOR + 0.02,
                0.26 - 0.006 * (i % 2) as f32,
            ],
            [x, (low + FLOOR) / 2.0, HZ - 0.17],
            Coat::White,
        )));
        if i % 2 == 1 {
            parts.push(slab([1.15, 1.15, 0.12], [x, 6.0, HZ - 0.06], Coat::Room));
            walls.push(slab([1.33, 1.33, 0.10], [x, 6.0, HZ - 0.075], Coat::Yellow));
        }
        if i > 0 {
            let edge = x + step / 2.0;
            let tall = roof(edge) + 0.1 - FLOOR;
            walls.push(slab(
                [0.12, tall, 0.30],
                [edge, FLOOR + tall / 2.0, front - 0.02],
                Coat::White,
            ));
        }
    }
    // The deck reaches into the wall behind it.
    let back = -HZ + 0.2;
    let deep = back - (BALCONY_FRONT - 0.2);
    walls.push(firm(slab(
        [HX * 2.0 + 0.4, DECK_TOP - FLOOR, deep],
        [0.0, (FLOOR + DECK_TOP) * 0.5, back - deep * 0.5],
        Coat::Ash,
    )));
    // The stand's riser, and seats on both its levels.
    walls.push(firm(slab(
        [HX * 2.0 - 5.0, 0.32, 0.95],
        [0.0, DECK_TOP + 0.15, -HZ - 0.65],
        Coat::White,
    )));
    parts.extend(bind_walls(walls));
    let mut rules = format!(
        "Lot --> Size(0.001,0.001,0.001) Split(Z) {{ ~1: A0 | ~1: A1 | ~1: A2 | ~1: B0 | ~1: B1 | ~1: B2 }}\n{SEAT}"
    );
    for (row, y, z) in [
        ("A", DECK_TOP - 0.01, -6.35),
        ("B", DECK_TOP + 0.30, -HZ - 0.95),
    ] {
        for (k, x) in [-7.3, -2.4, 2.5].into_iter().enumerate() {
            let mix = [3, 1, 0][k];
            rules.push_str(&format!(
                "\n{row}{k} --> Translate({x},{y:.2},{z:.2}) Size(4.8,0.66,0.46) Repeat(X,0.5) {{ Pick{mix} }}"
            ));
        }
    }
    for mix in [0, 1, 3] {
        rules.push_str(&format!("\nPick{mix} --> {}", MIXES[mix]));
    }
    parts.push(grammar(rules, &SEAT_COATS, &[]));
    parts.extend(railing(
        [-9.8, DECK_TOP, BALCONY_FRONT],
        [9.8, DECK_TOP, BALCONY_FRONT],
        1.0,
        0.30,
        Coat::White.into(),
    ));
    parts.push(slab(
        [HX * 2.0 + 0.44, 0.30, 0.05],
        [0.0, FLOOR + 0.125, BALCONY_FRONT - 0.215],
        Coat::Deep,
    ));
}

/// The roof: two swells of white sheet end to end, four bands along its
/// front edge and its back one, three masts that hold it.
fn rolling(parts: &mut Vec<Generator>) {
    let (near, far) = (BALCONY_FRONT - 0.75, HZ + 0.55);
    for side in [1.0, -1.0] {
        let x = side * ROOF / 2.0;
        // The bands stand out a hair past the sheet's ends.
        parts.push(firm(billow(
            [x - 0.006 * side, EAVES + 0.10, (near + far) / 2.0],
            [ROOF - 0.012, far - near],
            0.17 + 0.004 * side,
            ROLL,
            Coat::White,
        )));
        for (z, yaw, coats) in [(near, 0.0, BANDS), (far, PI, BANDS)] {
            // Behind, the same swell runs the other way about.
            let rise = if yaw == 0.0 { ROLL } else { -ROLL };
            parts.extend(
                Wave {
                    at: [x, EAVES - 0.16, z],
                    long: ROOF,
                    band: 0.145,
                    rise,
                    yaw,
                }
                .boards(0.12, coats),
            );
        }
    }
    // Rafters under the overhang, from the glass to the edge.
    for i in 0..9 {
        let x = -9.8 + 2.45 * i as f32;
        let y = roof(x) - 0.07;
        parts.push(slab([0.09, 0.20, 3.3], [x, y, near + 1.72], Coat::Ash));
    }
    for i in 0..5 {
        let x = -9.8 + i as f32 * 4.9;
        if i % 2 == 0 {
            // Three posts are masts, and go up through the roof.
            parts.push(firm(drum(
                0.15,
                4.2,
                14,
                [x, 2.2, BALCONY_FRONT],
                Coat::White,
            )));
            let tip = [x, 11.6, BALCONY_FRONT];
            parts.push(mast([x, 0.1, BALCONY_FRONT], tip, 0.17, Coat::White));
            parts.push(boss([0.13; 3], [8, 12], tip, BANDS[i / 2]));
            for (dx, z) in [(-2.45, near), (2.45, near), (-2.45, 0.6), (2.45, 0.6)] {
                let to = x + dx;
                if to.abs() < ROOF {
                    parts.push(cable(
                        [x, 11.2, BALCONY_FRONT],
                        [to, roof(to) + 0.16, z + 0.03],
                        0.018,
                    ));
                }
            }
        } else {
            parts.push(firm(drum(
                0.10,
                roof(x),
                12,
                [x, roof(x) / 2.0 + 0.06, BALCONY_FRONT],
                Coat::White,
            )));
        }
    }
}

/// The boathouse, rooted on its boat-hall floor.
fn boathouse() -> Generator {
    let mut parts = vec![
        firm(slab(
            [HX * 2.0 - 0.02, FLOOR - 0.02, 0.3],
            [0.0, FLOOR * 0.5, HZ - 0.18],
            Coat::Render,
        )),
        firm(slab(
            [HX * 2.0 - 0.6, 0.25, HZ * 2.0 - 0.6],
            [0.0, FLOOR + 0.1, 0.0],
            Coat::Ash,
        )),
    ];
    let mut trim = Vec::new();
    // End walls, white, each with a round window and players on it.
    for side in [-1.0_f32, 1.0] {
        let full = roof(side * HX) + 0.06;
        parts.push(firm(slab(
            [0.32, full, HZ * 2.0 - 0.1],
            [side * (HX - 0.14), full * 0.5, 0.0],
            Coat::Render,
        )));
        let face = side * (HX + 0.02);
        let yaw = if side > 0.0 { -PI / 2.0 } else { PI / 2.0 };
        trim.extend(
            Wave {
                at: [face + side * 0.02, 3.35, 0.0],
                long: 8.7,
                band: 0.24,
                rise: 0.30,
                yaw,
            }
            .boards(0.06, BANDS),
        );
        let (figure, toy) = if side > 0.0 {
            (Figure::Runner, Coat::Yellow)
        } else {
            (Figure::Swimmer, Coat::Sky)
        };
        trim.push(figure.drawn(
            [face + side * 0.004, 4.55, 0.0],
            quat_y(yaw),
            2.4,
            [Coat::Deep, toy],
        ));
    }
    // The back: a rower as long as a boat, and the Wave under him.
    trim.push(Figure::Rower.drawn(
        [0.0, 0.95, HZ - 0.026],
        quat_y(PI),
        3.0,
        [Coat::Deep, Coat::Orange],
    ));
    for (x, long) in [(-6.1, 7.4), (6.1, 7.4)] {
        trim.extend(
            Wave {
                at: [x, 2.3, HZ - 0.02],
                long,
                band: 0.24,
                rise: 0.28,
                yaw: PI,
            }
            .boards(0.06, BANDS),
        );
    }
    hall_front(&mut trim);
    hall_racks(&mut trim);
    clubroom(&mut trim);
    rolling(&mut trim);
    parts.extend(bind(trim));
    nest(
        firm(slab(
            [HX * 2.0 + 0.2, 0.2, HZ * 2.0 + 0.2],
            [0.0, 0.1, 0.0],
            Coat::Paving,
        )),
        parts,
    )
}

/// The slipway apron, its ramp down to the water, a boat on trestles, and
/// the club's flag.
fn slipway() -> Generator {
    let back = -HZ - 0.1;
    let deep = back - SLIP_FRONT;
    let mut parts = vec![
        // The ramp, its high edge under the apron's front.
        prim(
            solid(wedge([12.0, 0.36, 4.0], Coat::Paving.into())),
            [0.0, 0.0, SLIP_FRONT - 1.95],
            quat_y(PI),
        ),
    ];
    let (fx, fz) = (-11.2_f32, SLIP_FRONT + 0.7);
    parts.push(firm(drum(0.10, 1.6, 10, [fx, 0.9, fz], Coat::White)));
    parts.extend(banner(
        [fx, 0.1, fz],
        9.0,
        [0.95, 3.6],
        &[Coat::Sky, Coat::White, Coat::Yellow],
    ));
    // The boat that goes out next: hull up on two trestles, oars beside it.
    let (x, y, z) = (4.6, 0.92, -8.35);
    let mut boat = Vec::new();
    for part in shell([0.0; 3], 7.0, Coat::Orange, Coat::White) {
        boat.push(part);
    }
    boat = crate::catalogue::items::util::carried(boat, [x, y, z], quat_y(PI / 2.0), 1.0);
    parts.extend(boat);
    for side in [-1.7, 1.7] {
        for lean in [-1.0, 1.0] {
            parts.push(strut(
                [x + side, 0.12, z + lean * 0.34],
                [x + side, y - 0.10, z + lean * 0.10],
                0.028,
                8,
                Coat::Ash.into(),
            ));
        }
        parts.push(slab([0.08, 0.07, 0.42], [x + side, y - 0.13, z], Coat::Ash));
    }
    for (i, dz) in [0.72, 0.92].into_iter().enumerate() {
        parts.extend(oar(
            [x - 1.7, 0.215 + 0.01 * i as f32, z + dz - 0.2 * i as f32],
            [x + 1.6, 0.255, z + dz + 0.06],
            [Coat::Sky, Coat::Leaf][i],
        ));
    }
    parts.extend(tub([-8.9, 0.16, -7.75], 0.42, 3));
    parts.extend(tub([9.2, 0.16, -7.75], 0.42, 7));
    // A line for the bows, painted across the apron.
    parts.push(slab(
        [12.0, 0.02, 0.14],
        [0.0, 0.185, SLIP_FRONT + 0.35],
        Coat::Yellow,
    ));
    nest(
        firm(slab(
            [HX * 2.0 + 3.0, 0.18, deep],
            [-0.5, 0.09, back - deep * 0.5],
            Coat::Paving,
        )),
        bind(parts),
    )
}

/// The rack off the east end: two posts with three arms each, and a shell on
/// every arm.
fn rack() -> Generator {
    let mut parts = Vec::new();
    for z in [-2.6_f32, 2.6] {
        if z > 0.0 {
            parts.push(firm(drum(0.075, 2.8, 12, [RACK_X, 1.5, z], Coat::White)));
        }
        for y in [0.9_f32, 1.6, 2.3] {
            parts.push(slab([1.4, 0.08, 0.10], [RACK_X, y, z], Coat::White));
        }
        parts.push(boss([0.11; 3], [8, 12], [RACK_X, 2.95, z], Coat::Yellow));
    }
    for (y, hull, stripe) in [
        (0.9_f32, Coat::Yellow, Coat::White),
        (1.6, Coat::Leaf, Coat::White),
        (2.3, Coat::Sky, Coat::White),
    ] {
        for side in [-0.38, 0.38] {
            let coat = if side < 0.0 {
                [hull, stripe]
            } else {
                [stripe, hull]
            };
            parts.extend(shell([RACK_X + side, y + 0.17, 0.0], 8.0, coat[0], coat[1]));
        }
    }
    nest(
        firm(drum(0.075, 2.8, 12, [RACK_X, 1.5, -2.6], Coat::White)),
        bind(parts),
    )
}

fn build_tree() -> Generator {
    let (x0, x1) = (-12.2_f32, RACK_X + 0.9);
    let (z0, z1) = (SLIP_FRONT, HZ + 0.2);
    let mut root = footing(
        x1 - x0,
        z1 - z0,
        [(x0 + x1) * 0.5, (z0 + z1) * 0.5],
        CLEARANCE,
    );
    for part in [boathouse(), slipway(), rack()] {
        attach(&mut root, part);
    }
    root
}
