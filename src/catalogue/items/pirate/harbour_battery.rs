//! Harbour battery - the pirate landmark. A bastion of coral stone at the
//! water, its walls sloped and its corners hung with sentry boxes; bronze
//! guns on red carriages look out between white merlons, and more from the
//! ports below. On the gun deck the governor lives in the stern of the
//! galleon that was sent to arrest the last one, under a great red flag
//! with the sun on it.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    attach, battered, bind_walls, boss, carried, firm, footing, limb, nest, quat_x, quat_y, slab,
    worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::cargo::{cask, palm};
use super::coats::{BLUE, CREAM, Coat, Hue, OAK, RED, TEAL};
use super::figures::{Mark, parrot, scallop, sun};
use super::guns::{gun, shot};
use super::port::{arch, bollard, creeper, door, merlon, quay, room_light, sentry_box, window};
use super::rig::{
    band, bound, bracket, coil, great_flag, hanging_lantern, rod, shrouds, spar, wave,
};
use super::stern::{PROUD, Stern, bullseye, gunport};
use super::{PORT_BAND, fx};

pub struct HarbourBattery;

impl CatalogueEntry for HarbourBattery {
    fn slug(&self) -> &'static str {
        "harbour_battery"
    }
    fn name(&self) -> &'static str {
        "Harbour Battery"
    }
    fn description(&self) -> &'static str {
        "Bronze guns on a sloped coral bastion, sentry boxes, a galleon's stern on top and a great red flag."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Pirate]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        PORT_BAND
    }
    fn site(&self) -> SitePreference {
        SitePreference::Shore
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 15.0,
            min_spawn_dist: 34.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const QUAY: f32 = 0.36;
/// The bastion at its foot: half its width, its front and its back; how high
/// its gun deck lies and how far its walls lean in up to there.
const HALF: f32 = 9.1;
const FRONT: f32 = -6.4;
const BACK: f32 = 5.0;
const DECK: f32 = 5.1;
const LEAN: f32 = 0.95;
/// The foot of the stairs on the back wall, and one step of them.
const STEPS: usize = 12;
const RISE: f32 = (DECK - QUAY) / STEPS as f32;
const TREAD: f32 = 0.46;

/// The governor's cabin on the gun deck.
const CABIN: Stern = Stern {
    at: [0.0, DECK + 1.05, -0.55],
    half: 3.05,
    storey: 2.0,
    rows: 2,
    lights: 5,
    deep: 3.4,
    crown: 1.35,
    quarter: 0.82,
    dress: PROUD,
};

/// How far in the wall's face stands at the height `y`.
fn lean(y: f32) -> f32 {
    LEAN * (y - QUAY + 0.06) / (DECK - QUAY + 0.06)
}

/// The sloped mass, its cordon, and the merlons along its edge.
fn bastion() -> Vec<Generator> {
    let deep = BACK - FRONT;
    let mid = (FRONT + BACK) / 2.0;
    let mut parts = vec![firm(battered(
        [2.0 * HALF, DECK - QUAY + 0.06, deep],
        [0.0, QUAY - 0.06, mid],
        [LEAN / HALF, 2.0 * LEAN / deep],
        0.10,
        Coat::Coral,
    ))];
    // A foot of pink stone, a white cordon under the parapet.
    let [w, front, back] = [HALF - LEAN, FRONT + LEAN, BACK - LEAN];
    for (y, out, thick, coat) in [
        (DECK - 0.34, 0.09, 0.17, Coat::Plain(Hue::Cream)),
        (DECK - 0.68, 0.06, 0.09, Coat::Plain(Hue::Pink)),
    ] {
        let off = lean(y) - LEAN - out;
        parts.push(rod(
            [-w + off, y, front + off],
            [w - off, y, front + off],
            thick,
            coat,
        ));
        parts.push(rod(
            [-w + off, y, back - off],
            [w - off, y, back - off],
            thick,
            coat,
        ));
        for e in [-1.0, 1.0] {
            parts.push(rod(
                [e * (w - off), y, front + off],
                [e * (w - off), y, back - off],
                thick * 0.985,
                coat,
            ));
        }
    }
    parts.push(firm(slab(
        [2.0 * w - 0.4, 0.10, back - front - 0.4],
        [0.0, DECK + 0.012, (front + back) / 2.0],
        Coat::Flags,
    )));
    // The parapet: a low sill all round, merlons with round heads on it.
    let thick = 0.74;
    let mut wall = Vec::new();
    wall.push(firm(slab(
        [2.0 * w + 0.10, 0.52, thick],
        [0.0, DECK + 0.22, front + thick / 2.0 - 0.03],
        Coat::White,
    )));
    for e in [-1.0, 1.0] {
        wall.push(firm(slab(
            [thick, 0.515, back - front - thick],
            [
                e * (w - thick / 2.0 + 0.03),
                DECK + 0.22,
                (front + back) / 2.0 + 0.3,
            ],
            Coat::White,
        )));
    }
    // The stairs come up at the right end of the back (+X).
    wall.push(firm(slab(
        [2.0 * w - 1.9, 0.51, 0.60],
        [-0.95, DECK + 0.22, back - 0.27],
        Coat::White,
    )));
    for (x, wide) in [
        (-6.85, 1.05),
        (-4.85, 1.25),
        (-1.95, 1.35),
        (1.95, 1.35),
        (4.85, 1.25),
        (6.85, 1.05),
    ] {
        wall.extend(merlon(
            [x, DECK + 0.46, front + thick / 2.0 - 0.03],
            0.0,
            [wide, 1.02, thick + 0.06],
            Coat::White,
        ));
    }
    for e in [-1.0, 1.0] {
        for z in [-2.9, -0.7, 1.5, 3.3] {
            wall.extend(merlon(
                [e * (w - thick / 2.0 + 0.03), DECK + 0.46, z],
                FRAC_PI_2,
                [1.25, 1.0, thick + 0.06],
                Coat::White,
            ));
        }
    }
    parts.extend(bind_walls(wall));
    parts
}

/// The water gate in the middle of the front: a white pavilion that stands
/// out of the slope, its arched door, a shell and two lamps.
fn water_gate() -> Vec<Generator> {
    let face = FRONT - 0.32;
    let top = DECK - 0.55;
    let mut parts = vec![firm(slab(
        [4.4, top - QUAY + 0.05, 2.2],
        [0.0, (top + QUAY) / 2.0, face + 1.1],
        Coat::White,
    ))];
    parts.push(firm(slab(
        [4.9, 0.24, 2.4],
        [0.0, top + 0.10, face + 1.08],
        CREAM,
    )));
    parts.push(slab(
        [4.7, 0.13, 2.3],
        [0.0, top - 0.10, face + 1.085],
        Coat::Plain(Hue::Pink),
    ));
    parts.push(slab(
        [4.62, 0.40, 2.3],
        [0.0, QUAY + 0.18, face + 1.09],
        Coat::Plain(Hue::Pink),
    ));
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.46, top - QUAY - 0.4, 0.22],
            [e * 1.90, (top + QUAY) / 2.0, face - 0.03],
            CREAM,
        ));
        for y in [QUAY + 0.55, top - 0.36] {
            parts.push(slab([0.58, 0.18, 0.30], [e * 1.90, y, face - 0.04], CREAM));
        }
        parts.extend({
            let (iron, end) = bracket([e * 1.90, 3.35, face - 0.12], 0.55);
            let mut lamp = iron;
            lamp.extend(hanging_lantern(end, 0.58, 0.05, Some(2.3)));
            lamp
        });
    }
    // The door stands under a fan of light and a shell.
    parts.extend(door([0.0, QUAY, face - 0.01], 0.0, [1.90, 2.05], TEAL));
    parts.push(slab(
        [1.84, 0.98, 0.06],
        [0.0, QUAY + 2.62, face - 0.005],
        room_light(),
    ));
    parts.extend(scallop([0.0, QUAY + 2.26, face - 0.10], 0.78, 11));
    parts.extend(arch(
        [0.0, QUAY + 2.20, face - 0.02],
        0.98,
        [0.32, 0.26],
        [Coat::Plain(Hue::Pink), CREAM],
    ));
    parts
}

/// The lower tier: gunports in the slope, their lids up, bronze looking out.
fn lower_tier() -> Vec<Generator> {
    let y = 2.35;
    let z = FRONT + lean(y) - 0.02;
    let tilt = (LEAN / (DECK - QUAY)).atan();
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        for x in [3.75, 6.15] {
            let mut port = gunport([0.0; 3], 0.92, RED);
            port.push(slab([1.30, 0.16, 0.16], [0.0, 0.56, -0.03], CREAM));
            for f in [-1.0, 1.0] {
                port.push(slab([0.17, 0.98, 0.14], [f * 0.55, 0.0, -0.025], CREAM));
            }
            parts.extend(carried(port, [e * x, y, z], quat_x(tilt), 1.0));
            // A muzzle: its swell, its ring, its bore.
            parts.push(limb(
                &[
                    [e * x, y - 0.02, z + 0.15, 0.17],
                    [e * x, y + 0.02, z - 0.62, 0.135],
                    [e * x, y + 0.03, z - 0.78, 0.185],
                    [e * x, y + 0.035, z - 0.90, 0.150],
                ],
                [12, 2],
                Coat::Bronze,
            ));
            parts.push(rod(
                [e * x, y + 0.035, z - 0.80],
                [e * x, y + 0.037, z - 0.915],
                0.085,
                Coat::Dark,
            ));
        }
    }
    parts
}

/// The cabin's own house behind the stern: planked walls on a stone sole, a
/// deck on top, a door to the stairs.
fn cabin() -> Vec<Generator> {
    let z = CABIN.at[2];
    let back = 3.05;
    let mut parts = CABIN.build();
    parts.extend(CABIN.lanterns(1.05, None));
    parts.push(firm(slab(
        [2.0 * CABIN.half - 0.1, 1.12, back - z - 0.5],
        [0.0, DECK + 0.50, (back + z) / 2.0 + 0.2],
        Coat::White,
    )));
    let roof = CABIN.top();
    parts.push(firm(slab(
        [2.0 * CABIN.half - 0.35, 0.12, back - z - 0.45],
        [0.0, roof + 0.03, (back + z) / 2.0 + 0.25],
        Coat::Lying(Hue::Sun, 0.20),
    )));
    for e in [-1.0, 1.0] {
        parts.push(rod(
            [e * (CABIN.half - 0.18), roof + 0.62, z + 0.9],
            [e * (CABIN.half - 0.18), roof + 0.62, back - 0.1],
            0.055,
            RED,
        ));
        for i in 0..4 {
            let z = z + 1.1 + 0.72 * i as f32;
            parts.push(rod(
                [e * (CABIN.half - 0.18), roof, z],
                [e * (CABIN.half - 0.18), roof + 0.62, z],
                0.035,
                CREAM,
            ));
        }
        parts.extend(window(
            [e * 1.75, DECK + 2.0, z + CABIN.deep + 0.02],
            PI,
            [0.95, 1.10],
            Some(TEAL),
        ));
        parts.extend(carried(
            bullseye([0.0; 3], 0.36, Coat::Gold),
            [e * 1.2, DECK + 4.05, z + CABIN.deep + 0.04],
            quat_y(PI),
            1.0,
        ));
        parts.push(slab(
            [2.0, 0.42, 0.14],
            [e * 1.9, DECK + 0.62, z + 0.49],
            Coat::Plain(Hue::Pink),
        ));
    }
    parts.extend(window(
        [0.0, DECK + 2.0, z + CABIN.deep + 0.021],
        PI,
        [0.95, 1.10],
        None,
    ));
    // Her door is in the side the stairs come up on, over two steps.
    let side = CABIN.half + 0.01;
    parts.extend(door(
        [side, DECK + 1.06, 1.55],
        -FRAC_PI_2,
        [1.05, 1.95],
        TEAL,
    ));
    for (i, out) in [0.86, 0.46].into_iter().enumerate() {
        let high = 0.36 * (i + 1) as f32;
        parts.push(firm(slab(
            [out, high, 1.45 - 0.01 * i as f32],
            [side - 0.10 + out / 2.0, DECK + 0.05 + high / 2.0, 1.55],
            Coat::White,
        )));
    }
    parts
}

/// The great flag's own device, laid on both faces of its cloth: the sun
/// over two crossed cutlasses.
fn device(hoist: [f32; 3], [long, high]: [f32; 2]) -> Vec<Generator> {
    let [hx, hy, hz] = hoist;
    let mut parts = Vec::new();
    let place =
        |x: f32, y: f32, off: f32| [hx + x, hy - high / 2.0 + y, hz + wave(x / long, long) + off];
    let mid = 0.40 * long;
    for f in [-1.0, 1.0] {
        for e in [-1.0, 1.0] {
            // A blade that curves up to its point, a guard, a grip.
            let run: Vec<[f32; 4]> = (0..7)
                .map(|k| {
                    let t = k as f32 / 6.0;
                    let x = mid + e * high * (-0.40 + 0.84 * t);
                    let y = high * (-0.36 + 0.66 * t - 0.12 * (PI * t).sin());
                    let [x, y, z] = place(x, y, f * 0.095);
                    [x, y, z, if k == 6 { 0.015 } else { 0.060 + 0.030 * t }]
                })
                .collect();
            for pair in run.windows(2) {
                let [[ax, ay, az, a], [bx, by, bz, b]] = [pair[0], pair[1]];
                parts.push(limb(&[[ax, ay, az, a], [bx, by, bz, b]], [6, 2], CREAM));
            }
            let [ax, ay, az] = place(mid - e * high * 0.40, -0.36 * high, f * 0.095);
            parts.push(rod(
                [ax - e * 0.16, ay + 0.12, az],
                [ax + e * 0.16, ay - 0.13, az],
                0.045,
                Coat::Gold,
            ));
            let [bx, by, bz] = place(mid - e * high * 0.50, -0.44 * high, f * 0.095);
            parts.push(rod([ax, ay, az], [bx, by, bz], 0.050, Coat::Gold));
        }
        let at = place(mid, 0.10 * high, f * 0.13);
        let face = sun([0.0; 3], 0.20 * high, 12);
        parts.extend(carried(
            face,
            at,
            quat_y(if f < 0.0 { 0.0 } else { PI }),
            1.0,
        ));
    }
    parts
}

/// The mast on the gun deck and its flag.
fn colours() -> (Vec<Generator>, Generator) {
    let foot = [-5.6, DECK, 2.1];
    let head = 16.2;
    let mut parts = vec![
        firm(spar(foot, [foot[0], head, foot[2]], [0.23, 0.10], CREAM)),
        boss(
            [0.21; 3],
            [8, 14],
            [foot[0], head + 0.14, foot[2]],
            Coat::Gold,
        ),
        firm(worn(
            [1.1, 0.55, 1.1],
            0.08,
            [foot[0], DECK + 0.25, foot[2]],
            RED,
        )),
    ];
    for i in 0..4 {
        let y = DECK + 1.3 + 1.5 * i as f32;
        parts.push(band(
            [foot[0], y, foot[2]],
            0.62,
            0.240 - 0.008 * i as f32,
            BLUE,
        ));
    }
    let feet: Vec<[f32; 3]> = [-0.8, 0.0, 0.8]
        .map(|z| [foot[0] - 2.15, DECK + 0.42, foot[2] + z])
        .to_vec();
    parts.extend(shrouds([foot[0], 12.4, foot[2]], &feet, 8, 0.026));
    let size = [5.6, 3.3];
    let hoist = [foot[0] + 0.17, head - 0.25, foot[2]];
    let flag = great_flag(
        hoist,
        size,
        &[
            Coat::Dyed(Hue::Red),
            Coat::Dyed(Hue::Red),
            Coat::Dyed(Hue::Red),
            Coat::Dyed(Hue::Red),
        ],
        true,
        device(hoist, size),
    );
    (parts, flag)
}

/// The stairs up the back to the gun deck, solid to the ground.
fn stairs() -> Vec<Generator> {
    let z = BACK + 0.30;
    let end = HALF - LEAN - 0.15;
    let mut parts = Vec::new();
    for i in 0..STEPS {
        let top = QUAY + RISE * (i + 1) as f32;
        let x = end - TREAD * (STEPS - 1 - i) as f32;
        parts.push(firm(slab(
            [TREAD + 0.01, top - QUAY + 0.04, 1.35 - 0.006 * i as f32],
            [x - 0.55, (top + QUAY) / 2.0 - 0.02, z],
            Coat::White,
        )));
    }
    // The landing at the head, over to the gap in the parapet.
    parts.push(firm(slab(
        [1.9, DECK - QUAY + 0.02, 2.2],
        [end - 0.05, (DECK + QUAY) / 2.0 - 0.02, z - 0.55],
        Coat::White,
    )));
    let from = [end - TREAD * STEPS as f32 - 0.4, QUAY + 0.95, z + 0.62];
    let to = [end - 0.7, DECK + 0.95, z + 0.62];
    parts.push(rod(from, to, 0.05, RED));
    for i in 0..5 {
        let t = i as f32 / 4.0;
        let at = [0, 1, 2].map(|k| from[k] + (to[k] - from[k]) * t);
        parts.push(rod([at[0], at[1] - 0.98, at[2]], at, 0.040, OAK));
    }
    parts
}

fn build_tree() -> Generator {
    let (root, paving) = quay([21.4, 16.8], QUAY);
    let mut parts = vec![paving];
    parts.extend(bastion());
    parts.extend(water_gate());
    parts.extend(lower_tier());
    parts.extend(cabin());
    parts.extend(stairs());
    let [w, front] = [HALF - LEAN, FRONT + LEAN];
    for e in [-1.0, 1.0] {
        parts.extend(sentry_box(
            [e * (w + 0.05), DECK + 0.10, front - 0.05],
            0.98,
            2.35,
            Coat::White,
            Coat::Copper,
        ));
    }
    let (mast, flag) = colours();
    parts.extend(mast);
    // The guns on the deck, and what serves them.
    for x in [-5.85, -3.40, 0.0, 3.40, 5.85] {
        parts.extend(gun([x, DECK + 0.05, front + 1.75], 0.0, 1.12));
    }
    for (e, z) in [(1.0, 0.4), (-1.0, 0.4)] {
        parts.extend(gun([e * (w - 1.75), DECK + 0.05, z], -e * FRAC_PI_2, 1.12));
    }
    for x in [-4.6, 4.6] {
        parts.extend(shot([x, DECK + 0.05, front + 1.35], 0.125));
    }
    parts.extend(cask(
        [4.9, DECK + 0.05, 2.7],
        [0.34, 0.86],
        Hue::Red,
        Coat::Brass,
    ));
    parts.extend(cask(
        [5.6, DECK + 0.05, 2.9],
        [0.34, 0.86],
        Hue::Sun,
        Coat::Brass,
    ));
    // On the quay: guns' shot, a coil, palms, flowers on the wall.
    parts.extend(shot([-4.6, QUAY - 0.01, -7.55], 0.14));
    parts.extend(coil([3.5, QUAY, -7.5], 0.42, 4));
    parts.extend(cask(
        [4.7, QUAY - 0.01, -7.4],
        [0.36, 0.9],
        Hue::Sun,
        Coat::Brass,
    ));
    parts.extend(palm([9.85, QUAY - 0.1, -4.7], 7.6, [0.7, -1.1]));
    parts.extend(palm([-9.9, QUAY - 0.1, -3.2], 6.4, [-0.6, -0.9]));
    parts.extend(creeper(
        [7.9, QUAY - 0.02, FRONT - 0.10],
        &[
            [8.2, 3.4, FRONT + 0.55],
            [7.0, 3.0, FRONT + 0.45],
            [6.9, 1.6, FRONT + 0.15],
        ],
        0.34,
    ));
    for x in [-6.4, 6.4] {
        parts.push(bollard([x, QUAY - 0.02, -7.95], 0.85));
    }
    parts.extend(parrot(
        Mark::yawed([1.95, DECK + 1.46, front + 0.33], 0.3, 1.0),
        false,
    ));
    let mut parts = bound(parts);
    parts.push(flag);
    let mut root = nest(root, parts);
    attach(&mut root, footing(20.6, 16.0, [0.0, 0.0], 15.0));
    attach(
        &mut root,
        fx::powder_smoke([-3.4, DECK + 0.9, front - 0.6], 0x0B_A7),
    );
    root.audio = fx::harbour_swell();
    root
}
