//! All that is drawn about the steam dirigible's spar and gondola: the ropes,
//! the rail, her planking, the boiler's brass and pipes, somebody's armchair
//! at the bow, and the goods of her errand.
//!
//! Measures are the prototype's metres times `k`.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::seeded_defaults::OrnatenessTier;

use super::super::super::craftwork::{
    Coat, UPRIGHT, Work, along, device, faced, fp4, lamp, load, ropework, sky_loads, stock,
};
use super::super::kit::{SkyErrand, SkyKit};
use super::super::{HullPlan, SteamColours};
use super::cloth::World;
use super::{
    GONDOLA_X, ROPE_DEG, ROPE_X, SPAR_R, SPAR_X, deck_y, gondola_canvas, gondola_middle, half_beam,
    spar_y,
};

/// How far what stands on her deck is let into it (m).
const BEDDED: f32 = 0.004;

/// What her fittings are drawn from.
pub(super) struct Fit<'a> {
    plan: &'a HullPlan,
    k: f32,
    kit: &'a SkyKit,
    world: World,
    pair: [Coat; 2],
    timber: Coat,
    dark: Coat,
    pale: Coat,
    brass: Coat,
    rope: Coat,
    ornateness: OrnatenessTier,
}

impl<'a> Fit<'a> {
    pub(super) fn new(
        plan: &'a HullPlan,
        c: &SteamColours,
        kit: &'a SkyKit,
        ornateness: OrnatenessTier,
    ) -> Self {
        let world = World::of(kit);
        let timber = Coat::like(&c.timber);
        Self {
            plan,
            k: plan.len(1.0),
            kit,
            world,
            pair: world.pair(),
            timber,
            dark: timber.shade(0.45),
            pale: Coat::new([0.52, 0.36, 0.20], 0.80),
            brass: Coat::like(&c.fittings),
            rope: Coat::like(&c.rope),
            ornateness,
        }
    }

    /// The point `x` of her half-beam to the side on her deck, the share `t`
    /// of the way from her bow to her stern.
    fn deck(&self, x: f32, t: f32) -> Vec3 {
        let (zb, zs) = (self.plan.z(GONDOLA_X.0), self.plan.z(GONDOLA_X.1));
        Vec3::new(
            x * half_beam(self.plan, t),
            deck_y(self.plan),
            zb + (zs - zb) * t,
        )
    }
}

/// Her fittings in three drawings: what is rigged, what is built, what is
/// stowed.
pub(super) fn all(f: &Fit) -> Vec<Work> {
    let mut rigged = Work::new();
    ropes(&mut rigged, f);
    let mut built = Work::new();
    boat(&mut built, f);
    boiler(&mut built, f);
    let mut stowed = Work::new();
    armchair(&mut stowed, f);
    stow(&mut stowed, f);
    if f.ornateness != OrnatenessTier::Plain {
        lamps(&mut built, f);
    }
    if f.ornateness == OrnatenessTier::Ornate {
        swags(&mut stowed, f);
    }
    vec![rigged, built, stowed]
}

/// The fans of rope from her net to the spar, with a brass collar where each
/// pair meets it, and the gondola's own four from the spar's collars.
fn ropes(w: &mut Work, f: &Fit) {
    let k = f.k;
    let y = spar_y(f.plan);
    let a = ROPE_DEG.to_radians();
    for x in ROPE_X {
        let r = f.plan.radius(x) - 0.004 * k;
        let z = f.plan.z(x);
        for side in [1.0f32, -1.0] {
            let head = Vec3::new(side * r * a.cos(), r * a.sin(), z);
            let foot = Vec3::new(0.0, y + SPAR_R * 0.5 * k, z);
            w.line(f.rope, &[head, foot], 0.0060 * k);
            let way = (foot - head).normalize();
            w.rod(
                f.dark,
                (head + way * 0.012 * k).to_array(),
                (head + way * 0.060 * k).to_array(),
                0.012 * k,
                0.0,
            );
        }
        collar(w, f, z);
    }
    for t in [0.12f32, 0.88] {
        let z = f.deck(0.0, t).z;
        collar(w, f, z);
        for side in [1.0f32, -1.0] {
            let foot = f.deck(side * 0.9, t) + Vec3::Y * 0.085 * k;
            let head = Vec3::new(0.0, y, z);
            w.line(f.rope, &[foot, head], 0.0065 * k);
            let way = (head - foot).normalize();
            for d in [0.040, 0.085] {
                w.drum(
                    f.dark,
                    [0.017 * k, 0.016 * k],
                    (foot + way * d * k).to_array(),
                    along(Vec3::Z),
                    0.0,
                );
            }
        }
    }
    // The spar is scarfed and lashed of three timbers, capped with brass.
    for x in [0.32, 0.68] {
        let z = f.plan.z(x);
        for i in 0..4 {
            w.drum(
                f.rope,
                [(SPAR_R + 0.004) * k, 0.010 * k],
                [0.0, y, z + (i as f32 - 1.5) * 0.013 * k],
                along(Vec3::Z),
                0.0,
            );
        }
    }
    let z = f.plan.z(SPAR_X.0);
    w.drum(
        f.brass,
        [(SPAR_R + 0.004) * k, 0.036 * k],
        [0.0, y, z - 0.012 * k],
        along(Vec3::Z),
        0.0,
    )
    .drum(
        f.brass,
        [0.012 * k, 0.030 * k],
        [0.0, y, z + 0.018 * k],
        along(Vec3::Z),
        0.6,
    );
}

fn collar(w: &mut Work, f: &Fit, z: f32) {
    let k = f.k;
    w.drum(
        f.brass,
        [(SPAR_R + 0.005) * k, 0.018 * k],
        [0.0, spar_y(f.plan), z],
        along(Vec3::Z),
        0.0,
    );
}

/// The boat: seams, a brass strake under her gunwale, her deck laid pale,
/// and the rail on its posts with cloth laced between them.
fn boat(w: &mut Work, f: &Fit) {
    let k = f.k;
    let hull = gondola_canvas(f.plan);
    let [from, to] = [0.03, 0.97].map(|t| t * hull.length());
    for (off, coat, r) in [
        (0.035, f.brass, 0.0055),
        (0.085, f.dark, 0.0035),
        (0.135, f.dark, 0.0035),
        (0.185, f.dark, 0.0035),
    ] {
        for turn in [0.5 + off, 1.0 - off] {
            let turn = turn * hull.facets();
            hull.rope(w, coat, [[turn, from], [turn, to]], 7, r * k);
        }
    }
    const N: usize = 7;
    let rows: Vec<Vec3> = (0..=N)
        .map(|i| f.deck(0.92, 0.04 + 0.92 * i as f32 / N as f32))
        .collect();
    for pair in rows.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let long = a.z - b.z + 0.001;
        w.sheet_turned(
            f.pale,
            &[[-a.x, 0.0], [a.x, 0.0], [b.x, long], [-b.x, long]],
            [0.0, a.y + 0.004 * k, a.z],
            faced(Vec3::NEG_Z, Vec3::Y),
        );
        for i in 0..4 {
            let s = (i as f32 - 1.5) * 0.42;
            let up = 0.0035 * k;
            w.strip(
                f.dark,
                [
                    Vec3::new(s * a.x, a.y + up, a.z),
                    Vec3::new(s * b.x, b.y + up, b.z),
                ],
                [0.005 * k, 0.006 * k],
                Vec3::Y,
            );
        }
    }
    // The rail.
    let high = Vec3::Y * 0.090 * k;
    const T: [f32; 7] = [0.12, 0.25, 0.38, 0.5, 0.62, 0.75, 0.88];
    for side in [1.0f32, -1.0] {
        let feet = T.map(|t| f.deck(side * 0.9, t));
        for foot in feet {
            w.line(
                f.timber,
                &[foot - Vec3::Y * 0.004 * k, foot + high],
                0.0085 * k,
            );
        }
        w.line(f.timber, &feet.map(|p| p + high), 0.0105 * k);
        w.line(f.rope, &feet.map(|p| p + high * 0.5), 0.0045 * k);
    }
}

/// The boiler's hoops and rivets, its gauge, the pipe to a cylinder and a
/// flywheel abaft it, and what it burns in a bunker beside it.
fn boiler(w: &mut Work, f: &Fit) {
    let k = f.k;
    let zm = gondola_middle(f.plan);
    let yd = deck_y(f.plan);
    let mut b = Work::new();
    let iron = stock::IRON;
    for y in [0.004, 0.058, 0.112, 0.156] {
        b.drum(iron, [0.0735, 0.010], [0.0, y, 0.0], UPRIGHT, 0.0);
    }
    let mut rivets = Work::new();
    for y in [0.058, 0.112] {
        rivets.block(f.brass, [0.008, 0.008, 0.009], [0.0, y, 0.0730]);
    }
    b.round(&rivets, 10, 0.3);
    // A dome, and the gauge on its neck, looking aft at the driver.
    b.drum(f.brass, [0.058, 0.022], [0.0, 0.170, 0.0], UPRIGHT, 0.45)
        .rod(
            f.brass,
            [0.052, 0.130, -0.052],
            [0.052, 0.176, -0.066],
            0.006,
            0.0,
        );
    let mut gauge = Work::new();
    gauge
        .coin(f.brass, [0.024, 0.016], [0.0; 3])
        .coin(stock::LIME, [0.019, 0.020], [0.0; 3])
        .block_turned(
            stock::SHADE,
            [0.004, 0.018, 0.024],
            [0.0, 0.005, 0.0],
            fp4(Quat::from_rotation_z(-0.6)),
        );
    b.put(
        &gauge,
        Vec3::new(0.052, 0.186, -0.068),
        Quat::from_rotation_x(0.25),
    );
    // The door's hinge and latch, either side of the fire.
    for s in [-1.0f32, 1.0] {
        b.block(iron, [0.012, 0.014, 0.024], [s * 0.040, 0.030, 0.058]);
    }
    // The funnel's stays.
    for i in 0..3 {
        let a = TAU * i as f32 / 3.0 + 0.4;
        b.rod(
            iron,
            [0.064 * a.cos(), 0.154, 0.064 * a.sin()],
            [0.022 * a.cos(), 0.240, 0.022 * a.sin() - 0.020],
            0.0035,
            0.0,
        );
    }
    // The engine: a cylinder on a bed, its rod, and the wheel.
    let aft = -0.155;
    b.block(f.dark, [0.096, 0.018, 0.150], [0.0, 0.008, aft + 0.010])
        .rod(
            f.brass,
            [0.034, 0.120, -0.055],
            [0.034, 0.120, -0.092],
            0.007,
            0.0,
        )
        .rod(
            f.brass,
            [0.034, 0.122, -0.090],
            [0.034, 0.066, -0.102],
            0.007,
            0.0,
        )
        .rod(
            f.brass,
            [0.034, 0.052, -0.082],
            [0.034, 0.052, -0.146],
            0.021,
            0.0,
        )
        .rod(
            iron,
            [0.034, 0.052, -0.144],
            [0.034, 0.060, -0.196],
            0.006,
            0.0,
        );
    let mut wheel = Work::new();
    wheel.annulus(iron, [0.052, 0.014, 0.012], 12, 0.0);
    for i in 0..3 {
        let a = PI * i as f32 / 3.0;
        let d = Vec3::new(a.cos(), a.sin(), 0.0) * 0.048;
        wheel.rod(f.brass, (-d).to_array(), d.to_array(), 0.0045, 0.0);
    }
    wheel.coin(f.brass, [0.012, 0.020], [0.0; 3]);
    b.put(
        &wheel,
        Vec3::new(0.012, 0.060, aft - 0.040),
        Quat::from_rotation_y(FRAC_PI_2),
    )
    .rod(
        iron,
        [0.0, 0.060, aft - 0.040],
        [0.040, 0.060, aft - 0.040],
        0.007,
        0.0,
    )
    .block(f.dark, [0.014, 0.056, 0.022], [0.034, 0.030, aft - 0.040]);
    // Logs on the range, coal anywhere else.
    let bin = Vec3::new(-0.052, 0.0, -0.128);
    b.block(f.timber, [0.060, 0.044, 0.076], [bin.x, 0.020, bin.z]);
    for i in 0..5 {
        let x = bin.x + 0.0165 * (i as f32 - 2.0) * if i < 3 { 1.0 } else { 0.55 };
        if f.world == World::Range {
            let y = 0.044 + 0.014 * (i / 3) as f32;
            b.rod(
                f.pale,
                [x, y, bin.z - 0.044],
                [x, y, bin.z + 0.044],
                0.0090,
                0.0,
            );
        } else {
            let turn = fp4(Quat::from_rotation_y(i as f32 * 1.3) * Quat::from_rotation_x(0.5));
            let z = bin.z + 0.022 * ((i * 2) % 5) as f32 - 0.044;
            b.block_turned(stock::SHADE, [0.026, 0.022, 0.024], [x, 0.046, z], turn);
        }
    }
    w.put(&b.scaled(k), Vec3::new(0.0, yd, zm), Quat::IDENTITY);
}

/// Somebody has brought a wing chair, and it looks ahead.
fn armchair(w: &mut Work, f: &Fit) {
    let [cloth, lace] = f.pair;
    let seat = cloth.shade(1.25);
    let mut c = Work::new();
    for (x, z) in [
        (-0.034f32, -0.030f32),
        (0.034, -0.030),
        (-0.034, 0.032),
        (0.034, 0.032),
    ] {
        c.block(f.dark, [0.010, 0.022, 0.010], [x, 0.009, z]);
    }
    c.block(cloth, [0.088, 0.026, 0.080], [0.0, 0.030, 0.0])
        .block(seat, [0.062, 0.018, 0.066], [0.0, 0.049, 0.006])
        .stump(
            cloth,
            [0.086, 0.100, 0.020],
            [0.0, 0.088, -0.036],
            fp4(Quat::from_rotation_x(-0.10)),
            0.10,
        );
    for s in [-1.0f32, 1.0] {
        c.block(cloth, [0.016, 0.038, 0.074], [s * 0.038, 0.058, 0.0])
            .rod(
                seat,
                [s * 0.038, 0.079, -0.034],
                [s * 0.038, 0.079, 0.040],
                0.0105,
                0.0,
            )
            .block(cloth, [0.012, 0.046, 0.030], [s * 0.037, 0.110, -0.024]);
    }
    c.block(lace, [0.050, 0.030, 0.006], [0.0, 0.122, -0.027])
        .block(lace, [0.050, 0.006, 0.026], [0.0, 0.138, -0.038]);
    for x in [-0.016f32, 0.016] {
        c.coin(f.brass, [0.004, 0.014], [x, 0.092, -0.030]);
    }
    w.put(
        &c.scaled(f.k * 1.12),
        f.deck(0.0, 0.24) - Vec3::Y * BEDDED * f.k,
        Quat::IDENTITY,
    );
}

/// The goods of her errand: at her bow, and on the after deck, where they
/// are looked down on from behind.
fn stow(w: &mut Work, f: &Fit) {
    let k = f.k;
    let [strong, light] = f.pair;
    let boards = load::Kit {
        wood: f.timber,
        pale: f.pale,
        dark: stock::SHADE,
        cloth: stock::LIME,
    };
    let mut put = |what: Work, [x, t]: [f32; 2], turn: f32, by: f32| {
        w.put(
            &what.scaled(k * by),
            f.deck(x, t) - Vec3::Y * BEDDED * k,
            Quat::from_rotation_y(turn),
        );
    };
    match f.kit.errand {
        SkyErrand::Outing => {
            put(
                sky_loads::tea_table(light, stock::LIME),
                [0.30, 0.355],
                0.5,
                0.70,
            );
            put(sky_loads::dog(strong), [0.0, 0.115], 0.0, 0.85);
            put(sky_loads::hamper(), [0.0, 0.79], PI, 0.80);
        }
        SkyErrand::Post => {
            put(sky_loads::mail_sack(strong), [-0.28, 0.79], PI, 0.80);
            put(sky_loads::mail_sack(light), [0.38, 0.77], 2.5, 0.72);
            put(sky_loads::parcels(strong), [0.0, 0.105], 0.4, 0.62);
        }
        SkyErrand::Survey => {
            put(sky_loads::camera(f.dark), [0.0, 0.115], 0.0, 0.95);
            put(sky_loads::charts(f.dark), [-0.34, 0.78], 0.0, 0.80);
            put(sky_loads::armillary(f.dark), [0.32, 0.79], 0.4, 0.78);
        }
        SkyErrand::Freight => {
            put(load::barrel(&boards), [-0.36, 0.77], 0.0, 0.72);
            put(load::crate_of_fruit(&boards), [0.32, 0.79], 1.4, 0.66);
            put(load::goose(), [0.0, 0.115], 0.0, 0.72);
        }
        SkyErrand::Idle => {
            put(sky_loads::cat_bed(strong), [0.0, 0.79], 0.3, 0.72);
            put(ropework::coil(0.046, 1.0), [0.0, 0.110], 0.0, 1.0);
        }
    }
}

/// A post at each end for the lanterns an adorned ship burns, with the
/// housings, and her world's figure on a brass plate at the bow.
fn lamps(w: &mut Work, f: &Fit) {
    let k = f.k;
    let coats = [stock::IRON, f.brass, stock::LIME];
    for t in [0.05f32, 0.95] {
        let foot = f.deck(0.0, t);
        w.line(
            f.timber,
            &[foot - Vec3::Y * 0.010 * k, foot + Vec3::Y * 0.062 * k],
            0.0110 * k,
        )
        .put(
            &lamp::housing(f.kit.mood, coats).scaled(1.34 * k),
            foot + Vec3::Y * 0.10 * k,
            Quat::IDENTITY,
        );
        // What holds the glass, under it and over it.
        for y in [-0.040f32, 0.018] {
            let from = foot + Vec3::Y * (0.10 + y) * k;
            w.line(f.brass, &[from, from + Vec3::Y * 0.022 * k], 0.008 * k);
        }
    }
    // The spar's nose carries the plate under the lamp.
    let at = Vec3::new(0.0, spar_y(f.plan) - 0.054 * k, f.plan.z(ROPE_X[0]));
    for side in [-1.0f32, 1.0] {
        let mut plate = Work::new();
        plate.coin(f.brass, [0.050 * k, 0.012 * k], [0.0; 3]).coin(
            f.pair[0],
            [0.043 * k, 0.018 * k],
            [0.0; 3],
        );
        plate.put(
            &device::figure(f.kit.mood, f.brass, 0.034 * k),
            Vec3::Z * 0.013 * k,
            Quat::IDENTITY,
        );
        w.put(
            &plate,
            at + Vec3::X * side * 0.004 * k,
            Quat::from_rotation_y(side * FRAC_PI_2),
        );
    }
}

/// Swags of cloth round an ornate ship's rail.
fn swags(w: &mut Work, f: &Fit) {
    let k = f.k;
    const T: [f32; 7] = [0.12, 0.25, 0.38, 0.5, 0.62, 0.75, 0.88];
    for side in [1.0f32, -1.0] {
        for (i, pair) in T.windows(2).enumerate() {
            let [a, b] = [pair[0], pair[1]].map(|t| f.deck(side * 0.9, t) + Vec3::Y * 0.090 * k);
            let run = b - a;
            let half = run.length() / 2.0;
            let swag: Vec<[f32; 2]> = (0..=6)
                .map(|j| {
                    let a = PI * j as f32 / 6.0;
                    [0.062 * k * a.sin(), -half * a.cos()]
                })
                .collect();
            let out = run.cross(Vec3::Y).normalize() * -side;
            // The drawing's Y along the rail, its X down.
            let turn = faced(run, out);
            let x = Quat::from_array(turn.0) * Vec3::X;
            let swag: Vec<[f32; 2]> = if x.y > 0.0 {
                swag.iter().map(|p| [-p[0], p[1]]).collect()
            } else {
                swag
            };
            w.sheet_turned(
                f.pair[i % 2],
                &swag,
                ((a + b) / 2.0 + out * 0.012 * k).to_array(),
                turn,
            );
        }
    }
}
