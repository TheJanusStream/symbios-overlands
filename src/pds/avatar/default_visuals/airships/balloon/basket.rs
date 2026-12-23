//! The balloon's basket, and all that is lashed, hung and stowed about it.
//!
//! Her basket's body and her burner are prims; the rest is one drawing round
//! the middle of the rim ([`fittings`]), in the prototype's metres and set
//! down at her own size: the wicker in its courses, the padded rim over a
//! dark inside, the ropes, the burner's frame with its sleeves, gas and hose,
//! and what her errand has put into her. The basket stands open, so its goods
//! are what the chase camera looks down on.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::seeded_defaults::{OrnatenessTier, WearTier};

use super::super::super::craftwork::{
    Coat, UPRIGHT, Work, along, device, fp4, lamp, load, ropework, sky_loads, stock,
};
use super::super::kit::{SkyErrand, SkyKit};
use super::super::{BalloonColours, HullPlan};
use super::{BASKET_DROP, BASKET_HALF, BURNER_RISE, LAMP_OUT, STAFF, THROAT_X};

/// How far a load is let into the floor it stands on (m).
const BEDDED: f32 = 0.004;

/// Everything of her that is drawn about her basket, the middle of its rim
/// at the origin. `pair` is her world's two colours, for flags and swags.
pub(super) fn fittings(
    plan: &HullPlan,
    c: &BalloonColours,
    kit: &SkyKit,
    pair: [Coat; 2],
    ornateness: OrnatenessTier,
    wear: WearTier,
) -> Vec<Work> {
    let k = plan.len(1.0);
    let leather = Coat::like(&c.leather);
    let metal = Coat::like(&c.metal);
    let mut w = Work::new();
    wicker(&mut w, Coat::like(&c.wicker), leather, wear);
    // The ropes from the throat's ring to the corners, and the ring's fringe,
    // both in true metres: the throat is as wide as her envelope, not as her
    // length.
    let [hx, _, hz] = BASKET_HALF;
    let throat = plan.radius(THROAT_X) / k;
    for i in 0..4 {
        let a = TAU * (i as f32 + 0.5) / 4.0;
        let (sx, sz) = (a.cos().signum(), a.sin().signum());
        let ring = Vec3::new(
            throat * a.cos() * 0.98,
            BASKET_DROP + 0.005,
            throat * a.sin() * 0.98,
        );
        let corner = Vec3::new(sx * hx * 0.94, -0.012, sz * hz * 0.94);
        w.line(stock::HEMP, &[ring, corner], 0.006);
        // The burner's uprights, padded with leather as high as a head.
        let foot = Vec3::new(sx * hx * 0.80, 0.004, sz * hz * 0.80);
        let head = Vec3::new(sx * 0.05, BURNER_RISE, sz * 0.05);
        w.line(metal, &[foot, head], 0.007).rod(
            leather,
            foot.to_array(),
            foot.lerp(head, 0.52).to_array(),
            0.0125,
            0.0,
        );
    }
    burner(&mut w, metal);
    valance(&mut w, throat, pair);
    let mut goods = Work::new();
    stow(&mut goods, kit, pair, Coat::like(&c.wicker));
    dress(&mut w, c, kit, pair, ornateness);
    vec![w.scaled(k), goods.scaled(k)]
}

/// The wicker in courses, each withy over one stake and under the next, the
/// boot along the floor and the rim round a dark inside. What is worn has
/// been darned with new withies, paler than the old.
fn wicker(w: &mut Work, body: Coat, leather: Coat, wear: WearTier) {
    let [hx, hy, hz] = BASKET_HALF;
    let (light, mean, dark) = (body.shade(1.20), body.shade(0.88), body.shade(0.50));
    const COURSES: usize = 9;
    const COURSE: f32 = 0.0335;
    const STAKE: f32 = 0.062;
    let mut side = Work::new();
    // The stakes first, then every withy over one of them and under the
    // next.
    for i in 0..6 {
        let x = STAKE * (i as f32 - 2.5);
        side.block(dark, [0.014, 0.300, 0.014], [x, -0.168, hz + 0.004]);
    }
    for row in 0..COURSES {
        let y = -0.034 - COURSE * row as f32;
        let coat = [light, mean][row % 2];
        side.rod(
            coat,
            [-0.186, y, hz - 0.006],
            [0.186, y, hz - 0.006],
            0.0160,
            0.0,
        );
        for i in 0..3 {
            let x = STAKE * (2.0 * i as f32 - 2.5 + (row % 2) as f32);
            side.block(coat, [0.044, 0.026, 0.012], [x, y, hz + 0.008]);
        }
    }
    side.block(
        leather,
        [2.0 * hx - 0.045, 0.040, 0.016],
        [0.0, 0.026 - 2.0 * hy, hz - 0.012],
    );
    // The rim, a roll of leather, stitched.
    side.rod(
        leather,
        [-hx - 0.006, 0.010, hz + 0.004],
        [hx + 0.006, 0.010, hz + 0.004],
        0.019,
        0.0,
    );
    for x in [-0.13f32, -0.045, 0.045, 0.13] {
        side.drum(
            stock::HEMP,
            [0.0205, 0.006],
            [x, 0.010, hz + 0.004],
            along(Vec3::X),
            0.0,
        );
    }
    w.round(&side, 4, 0.0);
    // The dark inside.
    w.block(
        stock::SHADE,
        [2.0 * hx - 0.01, 0.010, 2.0 * hz - 0.01],
        [0.0, -0.001, 0.0],
    );
    // Rope handles on her two sides, to be carried by.
    for s in [-1.0f32, 1.0] {
        let at = |z: f32, y: f32, out: f32| Vec3::new(s * (hx + out), y, z);
        w.line(
            stock::HEMP,
            &[
                at(-0.055, -0.215, -0.004),
                at(-0.040, -0.238, 0.020),
                at(0.040, -0.238, 0.020),
                at(0.055, -0.215, -0.004),
            ],
            0.007,
        );
    }
    let darns: &[(f32, f32, f32)] = match wear {
        WearTier::Pristine => &[],
        WearTier::Worn => &[(PI, 0.07, -0.13)],
        WearTier::Battered => &[
            (PI, 0.07, -0.13),
            (FRAC_PI_2, -0.08, -0.17),
            (0.0, -0.05, -0.10),
        ],
    };
    for &(turn, x, y) in darns {
        let mut darn = Work::new();
        for i in 0..4 {
            let y = y + 0.022 * (i as f32 - 1.5);
            darn.block(stock::LIME, [0.090, 0.012, 0.016], [x, y, hz + 0.003]);
        }
        for i in 0..3 {
            let x = x + 0.030 * (i as f32 - 1.0);
            darn.block(stock::HEMP, [0.010, 0.092, 0.018], [x, y, hz + 0.004]);
        }
        w.set(&darn, [0.0; 3], fp4(Quat::from_rotation_y(turn)));
    }
}

/// The burner's frame and coil, two gas bottles in the corners and the hoses.
fn burner(w: &mut Work, metal: Coat) {
    let y = BURNER_RISE;
    let mut side = Work::new();
    side.block(metal, [0.120, 0.012, 0.012], [0.0, y, 0.054]);
    w.round(&side, 4, 0.0);
    // The coil the gas runs through before it burns.
    let mut coil = Work::new();
    coil.annulus(stock::BRASS, [0.056, 0.010, 0.010], 10, 0.0);
    let flat = Quat::from_rotation_x(FRAC_PI_2);
    w.put(&coil, Vec3::Y * (y + 0.034), flat);
    for i in 0..4 {
        let a = TAU * i as f32 / 4.0;
        w.block(
            stock::BRASS,
            [0.008, 0.020, 0.008],
            [0.056 * a.cos(), y + 0.026, 0.056 * a.sin()],
        );
    }
    for s in [-1.0f32, 1.0] {
        let at = Vec3::new(s * 0.172, 0.0, 0.0);
        w.drum(
            stock::IRON,
            [0.036, 0.120],
            [at.x, 0.058, at.z],
            UPRIGHT,
            0.0,
        )
        .drum(
            stock::IRON,
            [0.036, 0.020],
            [at.x, 0.127, at.z],
            UPRIGHT,
            0.6,
        )
        .drum(
            stock::BRASS,
            [0.009, 0.026],
            [at.x, 0.146, at.z],
            UPRIGHT,
            0.0,
        )
        .drum(
            stock::BRASS,
            [0.0375, 0.014],
            [at.x, 0.094, at.z],
            UPRIGHT,
            0.0,
        );
        let hose = [
            Vec3::new(s * 0.172, 0.152, 0.0),
            Vec3::new(s * 0.130, 0.176, 0.0),
            Vec3::new(s * 0.060, y - 0.010, 0.0),
        ];
        w.line(stock::SHADE, &hose, 0.006);
    }
}

/// The fringe under the ring at her throat: sixteen points in her world's
/// two colours.
fn valance(w: &mut Work, throat: f32, pair: [Coat; 2]) {
    let half = throat * (PI / 16.0).tan();
    let mut two = Work::new();
    for (i, coat) in pair.into_iter().enumerate() {
        let turn = Quat::from_rotation_y(TAU * i as f32 / 16.0);
        two.sheet_turned(
            coat,
            &[
                [-half, 0.0],
                [half, 0.0],
                [half * 0.25, -0.092],
                [-half * 0.25, -0.092],
            ],
            (turn * Vec3::new(0.0, BASKET_DROP - 0.002, throat)).to_array(),
            fp4(turn),
        );
    }
    w.round(&two, 8, 0.0);
}

/// What her errand has put into the basket.
fn stow(w: &mut Work, kit: &SkyKit, pair: [Coat; 2], wood: Coat) {
    let mut put = |what: Work, [x, z]: [f32; 2], turn: f32, k: f32| {
        w.put(
            &what.scaled(k),
            Vec3::new(x, 0.004 - BEDDED * k, z),
            Quat::from_rotation_y(turn),
        );
    };
    let boards = load::Kit {
        wood: wood.shade(0.55),
        pale: wood,
        dark: stock::SHADE,
        cloth: stock::LIME,
    };
    match kit.errand {
        SkyErrand::Outing => {
            put(sky_loads::hamper(), [-0.075, -0.135], PI, 1.0);
            put(sky_loads::dog(pair[0]), [0.110, 0.140], 0.30, 1.0);
            put(load::blanket(&boards), [0.090, -0.150], 0.1, 0.8);
        }
        SkyErrand::Post => {
            put(sky_loads::mail_sack(pair[0]), [-0.095, -0.135], PI, 1.0);
            put(sky_loads::parcels(pair[0]), [0.090, -0.130], PI + 0.1, 0.95);
            put(sky_loads::mail_sack(pair[1]), [0.080, 0.140], 0.4, 0.85);
        }
        SkyErrand::Survey => {
            put(
                sky_loads::telescope(wood.shade(0.55)),
                [0.085, 0.130],
                0.25,
                1.0,
            );
            put(
                sky_loads::charts(wood.shade(0.55)),
                [-0.095, -0.140],
                0.0,
                1.0,
            );
            put(
                sky_loads::armillary(wood.shade(0.55)),
                [0.095, -0.135],
                0.6,
                0.95,
            );
        }
        SkyErrand::Freight => {
            put(load::crate_of_fruit(&boards), [-0.085, -0.130], 0.0, 0.85);
            put(load::goose(), [0.105, 0.120], 0.35, 0.95);
            put(
                load::crate_of_fruit(&boards),
                [0.105, -0.135],
                FRAC_PI_2,
                0.75,
            );
        }
        SkyErrand::Idle => {
            put(sky_loads::cat_bed(pair[0]), [-0.085, -0.130], 0.1, 1.0);
            put(ropework::coil(0.055, 1.0), [0.095, -0.135], 0.0, 1.0);
            put(load::herbs(0.10), [0.100, 0.130], 0.4, 0.9);
        }
    }
}

/// What her ladder of ornament hangs about the basket: from the first rung
/// the ballast, the lamp's housing, a coil at her tail and the figure of her
/// world on a board ahead; on the second swags all round and the flagstaff.
fn dress(w: &mut Work, c: &BalloonColours, kit: &SkyKit, pair: [Coat; 2], tier: OrnatenessTier) {
    if tier == OrnatenessTier::Plain {
        return;
    }
    let [hx, _, hz] = BASKET_HALF;
    let bag = sky_loads::sandbag(Coat::like(&c.sand));
    for sx in [-1.0f32, 1.0] {
        for sz in [-0.68f32, -0.30, 0.30, 0.68] {
            w.put(
                &bag,
                Vec3::new(sx * (hx + 0.030), 0.004, sz * hz),
                Quat::IDENTITY,
            );
        }
    }
    let coats = [stock::IRON, stock::BRASS, stock::LIME];
    let [x, y] = LAMP_OUT;
    w.put(
        &lamp::housing(kit.mood, coats).scaled(1.4),
        Vec3::new(-(hx + x), y, 0.0),
        Quat::IDENTITY,
    );
    // The trail rope, coiled and hung on her tail.
    let hung = Quat::from_rotation_x(-FRAC_PI_2);
    w.put(
        &ropework::coil(0.058, 1.0),
        Vec3::new(0.0, -0.115, -hz - 0.004),
        hung,
    )
    .line(
        stock::HEMP,
        &[
            Vec3::new(0.0, 0.0, -hz - 0.018),
            Vec3::new(0.0, -0.062, -hz - 0.014),
        ],
        0.007,
    );
    // Her world's figure on a board on her bow.
    w.coin(pair[1], [0.074, 0.012], [0.0, -0.125, hz + 0.010])
        .coin(pair[0], [0.066, 0.014], [0.0, -0.125, hz + 0.011]);
    w.put(
        &device::figure(kit.mood, pair[1], 0.052),
        Vec3::new(0.0, -0.125, hz + 0.021),
        Quat::IDENTITY,
    );
    if tier != OrnatenessTier::Ornate {
        return;
    }
    let mut side = Work::new();
    for (i, x) in [-0.144f32, -0.048, 0.048, 0.144].into_iter().enumerate() {
        let swag: Vec<[f32; 2]> = (0..=6)
            .map(|j| {
                let a = PI * j as f32 / 6.0;
                [x - 0.049 * a.cos(), -0.052 * a.sin()]
            })
            .collect();
        side.sheet(pair[i % 2], &swag, hz + 0.014);
    }
    w.round(&side, 4, 0.0);
    let [foot, head] = STAFF.map(Vec3::from);
    w.line(Coat::like(&c.metal), &[foot, head], 0.0075).drum(
        stock::BRASS,
        [0.013, 0.022],
        (head + Vec3::Y * 0.008).to_array(),
        UPRIGHT,
        0.4,
    );
}
