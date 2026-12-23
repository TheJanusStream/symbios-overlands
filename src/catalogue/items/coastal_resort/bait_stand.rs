//! Bait stand - the fishing hamlet's shop (#972). A counter made of a boat's
//! side, four crooked posts, and a striped awning so often patched that nobody
//! knows its first colours. Over it hangs the sign, a fish as long as its
//! painter, and the catch, the pails and the brass scales are out in front.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    boss, cut_round, firm, footing, id_quat, nest, plus, quat_mul, quat_x, quat_y, quat_z, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::{Fp3, Generator};
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::RESORT_POOR;
use super::beach::{heap, pail};
use super::coats::{Coat, Hue};
use super::crab_traps::{creel, fish_box};
use super::drift::{boarding, catch, crooked, fish, float, jar, net};
use super::figures::{crab, gull};
use super::icing::{Awning, Icing, bound, knob, scallops, shell, starfish};

pub struct BaitStand;

impl CatalogueEntry for BaitStand {
    fn slug(&self) -> &'static str {
        "bait_stand"
    }
    fn name(&self) -> &'static str {
        "Bait Stand"
    }
    fn description(&self) -> &'static str {
        "A counter of old boat boards under a patched awning, its sign a painted fish."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CoastalResort]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        RESORT_POOR
    }
    fn site(&self) -> SitePreference {
        SitePreference::Shore
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 26.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const CLEARANCE: f32 = 2.5;
/// The counter's top, and where its front stands.
const TOP: f32 = 0.98;
const FRONT: f32 = -0.62;
/// Its back wall.
const BACK: f32 = 1.05;

const BLUE: Coat = Coat::Paint(Hue::OldBlue);
const PALE: Coat = Coat::Paint(Hue::OldWhite);
const WOOD: Coat = Coat::Paint(Hue::Drift);

/// Counter, back wall and the four posts.
fn booth() -> Vec<Generator> {
    let mut parts = vec![
        firm(slab(
            [2.70, TOP + 0.10, 0.62],
            [0.0, TOP / 2.0 - 0.09, FRONT + 0.36],
            Coat::Upright(Hue::Drift, 0.12),
        )),
        footing(2.6, 1.55, [0.0, 0.22], CLEARANCE),
        // The boards one serves on hide it.
        slab(
            [2.74, 0.10, 1.66],
            [0.0, 0.125, 0.21],
            Coat::Lying(Hue::Drift, 0.14),
        ),
    ];
    // Its face is a boat's side: lapped strakes, white under blue.
    let mut side = Icing::new();
    for i in 0..5 {
        let y = 0.10 + 0.182 * i as f32;
        let coat = [PALE, PALE, Coat::Paint(Hue::Aqua), BLUE, BLUE][i];
        side.block_turned(
            coat,
            [2.84 - 0.02 * i as f32, 0.205, 0.034],
            [0.0, y, -0.012 * (i % 2) as f32],
            quat_x(0.10),
        );
    }
    for x in [-1.38, 1.40] {
        side.stump(WOOD, [0.11, 0.98, 0.10], [x, 0.47, -0.01], id_quat(), 0.0);
    }
    side.block(WOOD, [3.02, 0.055, 0.86], [0.0, TOP - 0.005, 0.36]);
    side.block(
        Coat::Paint(Hue::Deck),
        [2.98, 0.030, 0.16],
        [0.0, TOP + 0.024, -0.03],
    );
    side.set(
        &shell(0.25, 7, [Coat::Paint(Hue::OldPink), PALE], PALE),
        [0.0, 0.42, -0.065],
        id_quat(),
    );
    for e in [-1.0, 1.0] {
        side.set(
            &starfish(0.10, Coat::Paint(Hue::Lemon)),
            [e * 0.78, 0.50, -0.05],
            quat_z(0.35 * e),
        );
    }
    parts.push(side.part([0.0, 0.0, FRONT], id_quat()));
    let hues = [
        Hue::Drift,
        Hue::OldWhite,
        Hue::OldBlue,
        Hue::OldPink,
        Hue::Drift,
    ];
    parts.push(boarding(2.90, 15, |_| 2.10, &hues, 7).part([0.0, 0.0, BACK], id_quat()));
    parts.push(firm(slab(
        [2.84, 2.10, 0.05],
        [0.0, 1.02, BACK + 0.04],
        WOOD,
    )));
    parts.push(boarding(2.90, 15, |_| 2.08, &hues, 17).part([0.0, 0.0, BACK + 0.08], quat_y(PI)));
    for (i, [x, z, high]) in [
        [-1.50, FRONT - 0.42, 2.34],
        [1.50, FRONT - 0.40, 2.38],
        [-1.52, BACK, 2.86],
        [1.52, BACK, 2.82],
    ]
    .into_iter()
    .enumerate()
    {
        let bow = 0.045 * [1.0, -1.0, 0.7, -0.6][i];
        parts.push(firm(crooked(
            [x, -0.45, z],
            [x, high, z],
            0.062,
            [bow, 0.4 * bow],
        )));
    }
    parts
}

/// The awning and what it hangs from: it falls to the front.
fn cover() -> Vec<Generator> {
    let awning = Awning {
        wide: 3.30,
        out: 2.28,
        fall: 0.56,
        skirt: 0.24,
        stripes: 9,
        coats: [Coat::Cloth(Hue::OldBlue), Coat::Cloth(Hue::OldWhite)],
    };
    let mut cloth = Icing::new();
    cloth.set(&awning.draw(), [0.0; 3], id_quat());
    for (x, out, hue, turn) in [
        (-1.05, 0.62, Hue::OldPink, 0.14),
        (0.50, 0.50, Hue::Lemon, -0.10),
        (1.18, 1.62, Hue::OldPink, 0.08),
        (-0.34, 1.70, Hue::Aqua, -0.12),
    ] {
        let half = awning.out / 2.0;
        let (y, share) = if out < half {
            (-awning.fall * 0.62 * out / half, 0.62)
        } else {
            (-awning.fall * (0.62 + 0.38 * (out - half) / half), 0.38)
        };
        cloth.block_turned(
            Coat::Cloth(hue),
            [0.38, 0.014, 0.32],
            [x, y + 0.010, -out],
            quat_mul(quat_x(-(awning.fall * share / half).atan()), quat_y(turn)),
        );
    }
    let from = [0.0, 2.90, BACK + 0.10];
    let mut parts = vec![cloth.part(from, id_quat())];
    // Behind it a net keeps the gulls off.
    parts.push(net(2.7, 0.62, [8, 2]).part([0.0, 2.80, BACK + 0.13], id_quat()));
    // The sign stands on the awning's front bar.
    let long = 2.05;
    let mut sign = Icing::new();
    sign.set(
        &fish(long, Coat::Paint(Hue::Aqua), Coat::Paint(Hue::Coral)),
        [long / 2.0, 0.0, 0.0],
        quat_z(-FRAC_PI_2),
    );
    // Its scales, an eye, a smile: a careful hand and a wide brush.
    for e in [-1.0, 1.0] {
        let z = 0.057 * e;
        for (i, x) in [0.42, 0.20, -0.02, -0.24].into_iter().enumerate() {
            let high = [0.24, 0.33, 0.38, 0.38][i];
            sign.block_turned(
                [PALE, Coat::Paint(Hue::Lemon)][i % 2],
                [0.055, high, 0.016],
                [x, 0.04, z],
                quat_z(0.10),
            );
        }
        sign.set(&knob(PALE, 0.062), [-0.69, 0.055, z], id_quat());
        sign.set(
            &knob(Coat::Iron, 0.036),
            [-0.70, 0.055, 1.75 * z],
            id_quat(),
        );
        sign.block_turned(
            BLUE,
            [0.13, 0.022, 0.016],
            [-0.86, -0.045, z * 0.9],
            quat_z(0.35),
        );
    }
    for e in [-1.0, 1.0] {
        sign.bar(
            WOOD,
            [e * 0.52, -0.10, 0.02],
            [e * 0.52, -0.62, 0.06],
            0.055,
        );
    }
    parts.push(sign.part([0.0, 3.02, BACK + 0.10 - 2.18], quat_z(0.035)));
    parts
}

/// The goods.
fn goods() -> Vec<Generator> {
    let y = TOP + 0.024;
    let mut parts = Vec::new();
    parts.extend(crab([-0.98, TOP + 0.040, FRONT - 0.02], 0.35, 1.2));
    // Brass scales with a fish that weighs more than it did this morning.
    let at = [0.86, y, FRONT + 0.30];
    let mut scales = Icing::new();
    scales.stump(
        Coat::Iron,
        [0.30, 0.06, 0.20],
        [0.0, 0.03, 0.0],
        id_quat(),
        0.3,
    );
    scales.bar(Coat::Brass, [0.0, 0.05, 0.0], [0.0, 0.42, 0.0], 0.034);
    scales.bar(Coat::Brass, [-0.24, 0.35, 0.0], [0.24, 0.41, 0.0], 0.026);
    scales.set(&knob(Coat::Brass, 0.035), [0.0, 0.45, 0.0], id_quat());
    for (e, high) in [(-1.0, 0.35), (1.0, 0.41)] {
        for f in [-1.0, 1.0] {
            scales.bar(
                Coat::Iron,
                [e * 0.24, high, 0.0],
                [e * 0.24 + f * 0.085, high - 0.21, 0.0],
                0.008,
            );
        }
    }
    scales.set(
        &fish(0.30, Coat::Paint(Hue::Sky), BLUE),
        [-0.38, 0.175, 0.0],
        quat_mul(quat_z(FRAC_PI_2), quat_y(1.2)),
    );
    parts.push(scales.part(at, quat_y(0.2)));
    for (e, high) in [(-1.0_f32, 0.35_f32), (1.0, 0.41)] {
        let pan = plus(at, [e * 0.235, high - 0.235, -e * 0.048]);
        parts.push(cut_round(
            &[(0.0, 0.0), (0.06, 0.0), (0.105, 0.028), (0.0, 0.026)],
            14,
            pan,
            Coat::Brass,
        ));
    }
    parts.push(fish_box(0.56, Hue::OldPink).part([-0.22, y, FRONT + 0.34], quat_y(-0.08)));
    let mut laid = Icing::new();
    for i in 0..4 {
        let coat = Coat::Paint([Hue::Sky, Hue::OldPink][i % 2]);
        laid.set(
            &fish(0.44, coat, Coat::Paint(Hue::Deep)),
            [
                0.22,
                0.225 + 0.012 * (i % 2) as f32,
                -0.12 + 0.08 * i as f32,
            ],
            quat_mul(
                quat_y(0.10 * i as f32 - 0.15),
                quat_mul(quat_z(-FRAC_PI_2), quat_y(1.35)),
            ),
        );
    }
    parts.push(laid.part([-0.22, y, FRONT + 0.34], quat_y(-0.08)));
    // Fish and floats under the awning's edge.
    let [a, b] = [[-1.47, 2.20, FRONT - 0.42], [0.30, 2.31, FRONT - 0.47]];
    parts.push(catch(a, b, 5, 0.50).here());
    let mut hung = Icing::new();
    for (i, hue) in [Hue::OldPink, Hue::Lemon, Hue::OldBlue]
        .into_iter()
        .enumerate()
    {
        let x = 1.02 + 0.17 * i as f32;
        hung.set(
            &float(0.075, hue),
            [x, 1.70 - 0.13 * (i % 2) as f32, FRONT - 0.48],
            id_quat(),
        );
        hung.bar(
            Coat::Rope,
            [x, 1.70, FRONT - 0.48],
            [x, 2.32, FRONT - 0.48],
            0.010,
        );
    }
    parts.push(hung.here());
    // Shelves on the back wall, jars of hooks and flies.
    let mut shelf = Icing::new();
    shelf.block(WOOD, [2.10, 0.040, 0.24], [0.0, 0.0, 0.0]);
    for (i, hue) in [
        Hue::Aqua,
        Hue::Coral,
        Hue::Lemon,
        Hue::Pistachio,
        Hue::OldPink,
        Hue::Sky,
    ]
    .into_iter()
    .enumerate()
    {
        let x = -0.88 + 0.35 * i as f32;
        let high = 0.19 + 0.05 * (i % 3) as f32;
        shelf.block(
            Coat::Paint(hue),
            [0.13, high, 0.13],
            [x, 0.02 + high / 2.0, 0.0],
        );
        shelf.block(PALE, [0.145, 0.040, 0.145], [x, 0.04 + high, 0.0]);
    }
    for y in [1.22, 1.66] {
        parts.push(shelf.part([0.0, y, BACK - 0.16], id_quat()));
    }
    // Pails of bait before the counter, a jar, a creel at the side.
    parts.extend(pail(
        [-0.72, 0.045, FRONT - 0.36],
        0.15,
        Coat::Paint(Hue::Aqua),
    ));
    parts.extend(pail(
        [-1.10, 0.045, FRONT - 0.30],
        0.13,
        Coat::Paint(Hue::OldPink),
    ));
    parts.extend(jar([0.94, 0.02, FRONT - 0.42], 0.46, Hue::OldBlue));
    parts.push(creel().part([1.86, 0.02, 0.30], quat_y(1.42)));
    let mut stand = heap([2.1, 1.75], 0.07);
    stand.transform.translation = Fp3([0.0, 0.0, -0.05]);
    parts.push(stand);
    parts.extend(gull([-1.50, 2.36, FRONT - 0.42], 1.9));
    // The lantern on its hook, over the scales.
    let lamp = [0.62, 1.80, FRONT + 0.10];
    let mut iron = Icing::new();
    iron.bar(
        Coat::Iron,
        plus(lamp, [0.0, 0.14, 0.0]),
        plus(lamp, [0.0, 0.655, 0.0]),
        0.014,
    );
    let mut cap = Icing::new();
    cap.stump(
        Coat::Iron,
        [0.17, 0.08, 0.17],
        [0.0, 0.14, 0.0],
        id_quat(),
        0.7,
    );
    cap.block(Coat::Iron, [0.14, 0.03, 0.14], [0.0, -0.115, 0.0]);
    iron.set(&cap, lamp, id_quat());
    parts.push(iron.here());
    parts.push(lit(
        boss([0.062, 0.095, 0.062], [8, 12], lamp, Coat::Globe),
        Lamp::Bulb { over: 1.75 },
    ));
    parts.push(scallops(2.86, 0.10, 14, [PALE, BLUE]).part([0.0, 2.12, BACK - 0.05], id_quat()));
    parts
}

fn build_tree() -> Generator {
    let mut parts = booth();
    parts.extend(cover());
    parts.extend(goods());
    let root = parts.remove(0);
    nest(root, bound(parts))
}
