//! Radio mast - a Post-Apocalypse secondary: the voice of the camps (#972).
//! A power line's pylon, painted in bands again, carries a dish that has
//! become a daisy, three loudspeaker horns in three colours, and a red lamp
//! at its head; the glass of its insulators is still there. Lines of
//! bunting run down from it to the ground on four sides, and the programme
//! is made in the round caravan at its foot.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    boss, cushion, drum, firm, footing, id_quat, limb, plus, quat_mul, quat_x, quat_y, slab,
    thrown, tipped, turned, turns, up_along,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::bodies::{ALL, Shell};
use super::coats::{BONE, CORAL, Coat, Hue, SUN, TURQUOISE};
use super::fx;
use super::garden::{flowers, grass, row, sunflower, tomato};
use super::salvage::{bunting, chimes, hub_cap, jar, pot, rim, rod, stamped, tyre};
use super::stencils::{Sign, cut, dot, petals, sign};
use super::yard::{G, door, stood, window, yard};

pub struct RadioMast;

impl CatalogueEntry for RadioMast {
    fn slug(&self) -> &'static str {
        "radio_mast"
    }
    fn name(&self) -> &'static str {
        "Radio Mast"
    }
    fn description(&self) -> &'static str {
        "Power pylon turned radio: a dish painted as a daisy, horns for the news, flags to the ground, a caravan studio."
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
        &[ThemeArchetype::PostApoc]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::POSTAPOC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 44.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The pylon's middle, and its levels: how high, and half how wide there.
const AT: [f32; 2] = [0.0, 0.95];
const LEVELS: [[f32; 2]; 8] = [
    [0.0, 1.16],
    [2.45, 0.96],
    [4.70, 0.78],
    [6.75, 0.62],
    [8.60, 0.48],
    [10.20, 0.37],
    [11.55, 0.30],
    [12.70, 0.25],
];
/// Its crossarms: their height and their reach.
const ARMS: [[f32; 2]; 2] = [[10.20, 2.35], [12.10, 1.70]];

/// The caravan, along X before the pylon.
const VAN: Shell = Shell {
    half: [1.62, 0.93, 0.94],
    at: [0.35, G + 1.32, -1.75],
    rise: 0.62,
    plan: 0.62,
};

fn build_tree() -> Generator {
    let mut whole = pylon();
    whole.extend(caravan());
    let mut root = stood(
        yard([4.4, 3.8]),
        footing(7.0, 6.0, [0.0, 0.0], 5.0),
        whole,
        vec![daisy(), horns(), flags(), porch()],
    );
    root.audio = fx::desolate_wind();
    root
}

fn pylon() -> Vec<Generator> {
    let [ax, az] = AT;
    let corner = |k: usize, [y, half]: [f32; 2]| {
        let (sx, sz) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][k % 4];
        [ax + sx * half, G + y, az + sz * half]
    };
    let mut parts = Vec::new();
    for k in 0..4 {
        let [x, _, z] = corner(k, LEVELS[0]);
        parts.push(firm(slab(
            [0.52, 0.42, 0.52],
            [x, G + 0.12, z],
            Coat::Concrete,
        )));
    }
    for (i, pair) in LEVELS.windows(2).enumerate() {
        let coat = if i % 2 == 0 { CORAL } else { BONE };
        let thick = 0.062 - 0.004 * i as f32;
        for k in 0..4 {
            parts.push(rod(corner(k, pair[0]), corner(k, pair[1]), thick, coat));
            parts.push(rod(corner(k, pair[1]), corner(k + 1, pair[1]), 0.026, coat));
            // Braces crosswise in each face, one passing before the other.
            let half = 0.024;
            parts.push(rod(corner(k, pair[0]), corner(k + 1, pair[1]), half, coat));
            parts.push(rod(corner(k + 1, pair[0]), corner(k, pair[1]), half, coat));
        }
    }
    let peak = [ax, G + 14.30, az];
    for k in 0..4 {
        parts.push(rod(corner(k, LEVELS[7]), peak, 0.028, CORAL));
    }
    // The arms, and on each the glass that held the wires.
    for [y, reach] in ARMS {
        for side in [-1.0, 1.0] {
            let tip = [ax + side * reach, G + y + 0.10, az];
            for z in [-0.30, 0.30] {
                parts.push(rod([ax + side * 0.30, G + y, az + z], tip, 0.028, BONE));
            }
            parts.push(rod([ax + side * 0.26, G + y + 0.62, az], tip, 0.024, BONE));
            for (k, share) in [1.0, 0.62].into_iter().enumerate() {
                let x = ax + side * reach * share;
                for d in 0..4 {
                    let at = [x, G + y - 0.02 - 0.085 * d as f32, az];
                    let r = 0.085 - 0.004 * ((d + k) % 2) as f32;
                    parts.push(drum(
                        r,
                        0.045,
                        12,
                        at,
                        if d == 0 { Coat::Iron } else { Coat::Mint },
                    ));
                }
                parts.push(rod(
                    [x, G + y + 0.08, az],
                    [x, G + y - 0.33, az],
                    0.014,
                    Coat::Iron,
                ));
                if k == 1 {
                    // It hangs from a bar between the arm's two rods.
                    let t = (share * reach - 0.30) / (reach - 0.30);
                    let bar = |z: f32| [x, G + y + 0.10 * t, az + z * (1.0 - t)];
                    parts.push(rod(bar(-0.31), bar(0.31), 0.020, BONE));
                }
            }
        }
    }
    // The lamp for whoever still flies, and the aerial past it.
    parts.push(drum(0.09, 0.10, 12, [ax, G + 14.26, az], Coat::Iron));
    parts.push(boss(
        [0.15, 0.17, 0.15],
        [10, 16],
        [ax, G + 14.42, az],
        Coat::Signal,
    ));
    parts.push(rod(
        [ax, G + 14.55, az],
        [ax, G + 15.35, az],
        0.014,
        Coat::Steel,
    ));
    parts
}

/// The dish: turquoise behind, a daisy before, its three legs and its horn.
fn daisy() -> Vec<Generator> {
    const R: f32 = 1.22;
    let look = quat_mul(quat_y(-0.42), quat_x(-1.20));
    let at = [AT[0] - 0.30, G + 6.55, AT[1] - 1.22];
    let on = |x: f32, up: f32, z: f32| plus(at, turned(look, [x, up, z]));
    let outline = [
        (0.0, -0.05),
        (0.40, -0.02),
        (0.80, 0.10),
        (R, 0.30),
        (R + 0.03, 0.315),
        (R, 0.33),
        (0.80, 0.135),
        (0.40, 0.02),
        (0.0, 0.0),
    ];
    let flat = quat_mul(look, quat_x(FRAC_PI_2));
    let mut parts = vec![
        tipped(thrown(&outline, 36, at, TURQUOISE), look),
        cut(&petals(13), [2.0; 2], on(0.0, 0.165, 0.0), flat, BONE),
        tipped(drum(0.34, 0.05, 24, on(0.0, 0.175, 0.0), SUN), look),
        tipped(drum(0.20, 0.05, 20, on(0.0, 0.19, 0.0), Coat::Amber), look),
        // What holds it to the pylon.
        rod(
            on(0.0, -0.02, 0.0),
            [AT[0], G + 6.72, AT[1] - 0.60],
            0.075,
            Coat::Iron,
        ),
        rod(
            on(0.35, 0.0, 0.0),
            [AT[0] + 0.60, G + 6.75, AT[1] - 0.62],
            0.035,
            Coat::Iron,
        ),
        rod(
            on(-0.35, 0.0, 0.0),
            [AT[0] - 0.60, G + 6.75, AT[1] - 0.62],
            0.035,
            Coat::Iron,
        ),
    ];
    for (_, turn) in turns(3) {
        let turn = turn + 0.52;
        parts.push(rod(
            on(1.12 * turn.cos(), 0.26, 1.12 * turn.sin()),
            on(0.05 * turn.cos(), 1.12, 0.05 * turn.sin()),
            0.016,
            Coat::Steel,
        ));
    }
    parts.push(tipped(
        drum(0.085, 0.20, 14, on(0.0, 1.14, 0.0), CORAL),
        look,
    ));
    parts
}

/// Three loudspeaker horns, trumpets of three colours.
fn horns() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (yaw, y, coat, heart) in [
        (0.75, 5.02, CORAL, SUN),
        (-0.62, 4.78, SUN, CORAL),
        (2.36, 4.95, TURQUOISE, BONE),
    ] {
        let out = turned(quat_y(yaw), [0.0, 0.0, -1.0]);
        let half = 0.80;
        let foot = [AT[0] + out[0] * half, G + y, AT[1] + out[2] * half];
        let aim = up_along([out[0], -0.14, out[2]]);
        let bell = [
            (0.05, -0.10),
            (0.06, 0.16),
            (0.11, 0.38),
            (0.22, 0.58),
            (0.42, 0.72),
            (0.43, 0.735),
            (0.40, 0.735),
            (0.20, 0.61),
            (0.09, 0.40),
            (0.0, 0.32),
        ];
        parts.push(tipped(thrown(&bell, 26, foot, coat), aim));
        parts.push(tipped(
            boss(
                [0.055, 0.12, 0.055],
                [8, 12],
                plus(foot, turned(aim, [0.0, 0.44, 0.0])),
                heart,
            ),
            aim,
        ));
        parts.push(tipped(
            drum(
                0.13,
                0.24,
                16,
                plus(foot, turned(aim, [0.0, -0.14, 0.0])),
                Coat::Iron,
            ),
            aim,
        ));
        parts.push(rod(
            foot,
            [AT[0] + out[0] * 0.55, G + y - 0.02, AT[1] + out[2] * 0.55],
            0.030,
            Coat::Iron,
        ));
    }
    parts
}

/// Bunting from the pylon to four posts.
fn flags() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, [x, z, high]) in [
        [3.95_f32, -2.55_f32, 1.70],
        [-3.95, -2.75, 2.45],
        [3.80, 3.30, 1.45],
        [-3.80, 3.30, 1.45],
    ]
    .into_iter()
    .enumerate()
    {
        let top = [
            AT[0] + 0.45 * x.signum(),
            G + 8.90,
            AT[1] + 0.42 * (z - AT[1]).signum(),
        ];
        let post = [x, G + high, z];
        parts.push(rod(
            [x, G - 0.15, z],
            plus(post, [0.0, 0.08, 0.0]),
            0.040,
            SUN,
        ));
        parts.push(drum(
            0.055,
            0.05,
            10,
            plus(post, [0.0, 0.09, 0.0]),
            Coat::Chrome,
        ));
        parts.extend(bunting(top, post, 0.55, 15 + i % 2));
    }
    // The arrow to the studio on the post by the path.
    parts.extend(sign(
        Sign::Way(-FRAC_PI_2),
        0.56,
        [-3.95, G + 2.10, -2.812],
        quat_y(-0.1),
    ));
    parts
}

fn caravan() -> Vec<Generator> {
    let [x, y, z] = VAN.at;
    let share = |h: f32| VAN.share_at(y + h);
    let mut parts = vec![
        VAN.body([20, 40], Coat::Worn(Hue::Bone)),
        VAN.skin(
            0.010,
            [share(-0.80), share(-0.20)],
            ALL,
            [6, 44],
            Coat::Worn(Hue::Turquoise),
        ),
        VAN.skin(0.016, [share(-0.205), share(-0.11)], ALL, [4, 44], SUN),
        slab([2.5, 0.14, 1.2], [x, G + 0.46, z], Coat::Dark),
        rod(
            [x + 1.35, G + 0.50, z],
            [x + 2.15, G + 0.46, z],
            0.045,
            Coat::Iron,
        ),
        rod(
            [x + 2.12, G + 0.46, z],
            [x + 2.12, G - 0.05, z],
            0.035,
            Coat::Iron,
        ),
        drum(0.085, 0.09, 12, [x + 2.14, G + 0.50, z], CORAL),
    ];
    for side in [-1.0, 1.0] {
        let out = quat_x(side * FRAC_PI_2);
        let hub = [x - 0.12, G + 0.29, z + side * 0.80];
        parts.push(firm(tyre(0.31, 0.19, hub, out, Coat::Rubber)));
        parts.extend(rim(0.31, plus(hub, [0.0, 0.0, side * 0.055]), out, CORAL));
    }
    // The studio's window, wide and lit, flowers under it; the door by it.
    let front = -VAN.half_width(x, y + 0.22);
    let pane = [x + 0.55, y + 0.24, z + front - 0.030];
    let lean = quat_x(0.10);
    parts.extend(window([0.98, 0.60], pane, lean, CORAL, Coat::Room));
    parts.push(slab(
        [1.02, 0.17, 0.20],
        [pane[0], y - 0.26, z + front - 0.10],
        CORAL,
    ));
    parts.push(slab(
        [0.96, 0.03, 0.15],
        [pane[0], y - 0.18, z + front - 0.10],
        Coat::Soil,
    ));
    parts.extend(row([pane[0], y - 0.165, z + front - 0.10], 0.92, 0.20, 1));
    parts.extend(door(
        [0.62, 1.44],
        [x - 0.52, G + 0.52, z - VAN.half_width(x - 0.5, y) - 0.012],
        id_quat(),
        [SUN, BONE],
        Coat::Room,
    ));
    parts.push(firm(slab(
        [0.74, 0.30, 0.34],
        [x - 0.52, G + 0.13, z - 1.22],
        Coat::Wood,
    )));
    // Portholes at the back and at the round end.
    for (dx, coat) in [(-0.80, Coat::Honey), (0.0, Coat::Room), (0.80, Coat::Honey)] {
        let mut glass = super::salvage::bulb([0.0; 3], [0.36, 0.03], coat);
        let face = quat_x(-FRAC_PI_2);
        let out = VAN.half_width(x + dx, y + 0.24);
        let at = [x + dx, y + 0.24, z + out + 0.012];
        glass.transform.translation.0 = plus(at, turned(face, [-0.18, -0.015, -0.18]));
        glass.transform.rotation = face;
        parts.push(glass);
        parts.push(dot(
            0.215,
            0.03,
            [x + dx, y + 0.24, z + out + 0.002],
            Coat::Chrome,
        ));
    }
    // On its roof: the lamp that says somebody is speaking, a rack of tins.
    let roof = y + VAN.half[1];
    parts.push(drum(0.08, 0.08, 12, [x - 0.55, roof - 0.02, z], Coat::Iron));
    parts.push(boss(
        [0.085, 0.11, 0.085],
        [8, 14],
        [x - 0.55, roof + 0.08, z],
        Coat::Signal,
    ));
    parts.push(limb(
        &[
            [x + 0.45, roof - 0.06, z + 0.10, 0.022],
            [x + 0.50, roof + 0.60, z + 0.90, 0.022],
            [x + 0.10, roof + 1.40, z + 1.60, 0.022],
            [AT[0] + 0.55, G + 4.40, AT[1] - 0.78, 0.022],
        ],
        [6, 5],
        Coat::Dark,
    ));
    parts.push(hub_cap(0.17, [x + 0.05, roof - 0.02, z], id_quat()));
    parts
}

/// The sail before the door, the chimes and the garden.
fn porch() -> Vec<Generator> {
    let mut parts = Vec::new();
    let [x, y, z] = VAN.at;
    let [high, low] = [y + 0.80, y + 0.42];
    let [near, far] = [z - 0.62, z - 1.86];
    let slope = (high - low).atan2(near - far);
    let long = (near - far).hypot(high - low);
    for i in 0..5 {
        let coat = if i % 2 == 0 { CORAL } else { BONE };
        let at = [
            x - 0.02 - 0.27 * i as f32,
            (high + low) / 2.0,
            (near + far) / 2.0,
        ];
        let size = [0.272, 0.028 + 0.004 * (i % 2) as f32, long];
        parts.push(tipped(slab(size, at, coat), quat_x(-slope)));
        parts.push(slab(
            [0.255, 0.15, 0.024],
            [at[0], low - 0.065, far - 0.008 - 0.004 * (i % 2) as f32],
            coat,
        ));
    }
    for dx in [0.10, -1.20] {
        parts.push(rod(
            [x + dx, G - 0.05, far + 0.03],
            [x + dx, low + 0.06, far + 0.03],
            0.026,
            Coat::Steel,
        ));
    }
    parts.push(chimes([x - 1.20, low - 0.06, far - 0.06], 5));
    parts.extend(jar([x - 0.55, low - 0.02, far + 0.10], Coat::Bulb));
    parts.push(rod(
        [x - 0.55, low - 0.02, far + 0.10],
        [x - 0.55, low + 0.05, far + 0.10],
        0.010,
        Coat::Dark,
    ));
    // A radio on a crate, its aerial up, and a chair of cushions to hear it.
    let set = [x - 1.95, G, z - 0.62];
    parts.push(firm(slab(
        [0.52, 0.44, 0.40],
        plus(set, [0.0, 0.20, 0.0]),
        Coat::Wood,
    )));
    parts.push(cushion(
        [0.21, 0.14, 0.10],
        [0.3; 2],
        [8, 18],
        plus(set, [0.0, 0.56, 0.0]),
        TURQUOISE,
    ));
    parts.push(dot(0.085, 0.03, plus(set, [0.08, 0.56, -0.10]), BONE));
    parts.push(dot(
        0.030,
        0.03,
        plus(set, [-0.10, 0.60, -0.10]),
        Coat::Chrome,
    ));
    parts.push(rod(
        plus(set, [-0.14, 0.66, 0.04]),
        plus(set, [-0.34, 1.06, 0.04]),
        0.010,
        Coat::Chrome,
    ));
    for (i, (dx, dz, coat)) in [(3.35, 0.30, SUN), (-1.35, 1.10, BONE)]
        .into_iter()
        .enumerate()
    {
        let at = [x + dx, G, z + dz];
        parts.push(firm(tyre(
            0.36,
            0.22,
            plus(at, [0.0, 0.10, 0.0]),
            id_quat(),
            coat,
        )));
        parts.push(drum(0.23, 0.10, 16, plus(at, [0.0, 0.15, 0.0]), Coat::Soil));
        let bed = plus(at, [0.0, 0.20, 0.0]);
        if i == 0 {
            parts.extend(sunflower(bed, 1.70, 0.26, 0.3));
            parts.extend(flowers(bed, 0.22, 0.34, 5, [CORAL, BONE], 1));
        } else {
            parts.extend(tomato(bed, 0.95, 7, 1));
        }
    }
    parts.extend(stamped(
        pot(0.12, 0.24, [0.0; 3], TURQUOISE),
        [x - 0.98, G, z - 1.24],
        id_quat(),
    ));
    parts.extend(flowers(
        [x - 0.98, G + 0.24, z - 1.24],
        0.10,
        0.28,
        6,
        [SUN, CORAL],
        2,
    ));
    for (i, [x, z]) in [
        [1.35, -0.35],
        [-1.25, -0.30],
        [1.30, 2.30],
        [-1.40, 2.25],
        [3.95, -2.40],
        [-3.90, -2.60],
        [2.60, -1.55],
        [-2.80, 0.60],
        [3.30, 1.20],
        [0.10, 3.40],
    ]
    .into_iter()
    .enumerate()
    {
        parts.extend(grass([x, G, z], 0.30 + 0.07 * (i % 2) as f32, i % 3));
    }
    let _ = PI;
    parts
}
