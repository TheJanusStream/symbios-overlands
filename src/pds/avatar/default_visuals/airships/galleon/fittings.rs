//! All that is drawn about the galleon's hull: her planks and rails, the
//! gallery round her stern windows, her figurehead, the ropes that carry
//! her, the ribs of her wing sails, and the goods on her deck.
//!
//! Everything is read off the sweeps that are drawn ([`Canvas`]): the hull
//! through its seven stations, the wings through their three. Measures are
//! the prototype's metres times `k`.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::catalogue::items::steampunk::wrought::arc;
use crate::seeded_defaults::{OrnatenessTier, WearTier};

use super::super::super::craftwork::{
    Coat, UPRIGHT, Work, along, device, faced, fp4, lamp, load, ropework, sky_loads, stock,
};
use super::super::canvas::{Brush, Canvas};
use super::super::kit::{SkyErrand, SkyKit};
use super::super::{GalleonColours, HullPlan};
use super::bag::World;
use super::{
    CASTLE_L, HALF_BEAM, HULL_X, RIG_DEG, RIG_X, SHEER, deck_y, hull_canvas, hull_points,
    wing_canvas,
};

/// How far what stands on her deck is let into it (m).
const BEDDED: f32 = 0.004;

/// What her fittings are drawn from: her plan, her colours, her world.
pub(super) struct Fit<'a> {
    pub(super) plan: &'a HullPlan,
    pub(super) k: f32,
    pub(super) kit: &'a SkyKit,
    pub(super) world: World,
    pub(super) pair: [Coat; 2],
    pub(super) wood: Coat,
    pub(super) pale: Coat,
    pub(super) seam: Coat,
    pub(super) gilt: Coat,
    pub(super) spar: Coat,
    pub(super) sail: Coat,
    pub(super) rope: Coat,
    pub(super) ornateness: OrnatenessTier,
    pub(super) wear: WearTier,
}

impl<'a> Fit<'a> {
    pub(super) fn new(
        plan: &'a HullPlan,
        c: &GalleonColours,
        kit: &'a SkyKit,
        ornateness: OrnatenessTier,
        wear: WearTier,
    ) -> Self {
        let world = World::of(kit);
        let wood = Coat::like(&c.hull);
        Self {
            plan,
            k: plan.len(1.0),
            kit,
            world,
            pair: world.pair(),
            wood,
            pale: Coat::new([0.50, 0.34, 0.19], 0.80),
            seam: if wood.luma() > 0.10 {
                wood.shade(0.35)
            } else {
                wood.shade(2.2)
            },
            gilt: Coat::like(&c.gilt),
            spar: Coat::like(&c.spars),
            sail: Coat::like(&c.sail),
            rope: Coat::like(&c.rope),
            ornateness,
            wear,
        }
    }

    /// Her deck at the share `t` from stem to transom: its half-breadth, its
    /// height and its place along her.
    fn deck(&self, t: f32) -> [f32; 3] {
        let pts = hull_points(self.plan, 0.0);
        let n = pts.len() - 1;
        let i = ((t * n as f32) as usize).min(n - 1);
        let f = t * n as f32 - i as f32;
        let (a, b) = (pts[i], pts[i + 1]);
        [
            a.1 + (b.1 - a.1) * f,
            a.0[1] + (b.0[1] - a.0[1]) * f,
            a.0[2] + (b.0[2] - a.0[2]) * f,
        ]
    }

    /// The point `x` of her half-breadth to the side on her deck.
    fn on_deck(&self, x: f32, t: f32) -> Vec3 {
        let [half, y, z] = self.deck(t);
        Vec3::new(x * half, y, z)
    }

    /// The share of her deck that ends at the castle's front.
    fn waist(&self) -> f32 {
        let hull = self.plan.length() * (HULL_X.1 - HULL_X.0);
        1.0 - self.plan.len(CASTLE_L) / hull
    }
}

/// Her fittings in two drawings, what is timber and what is stowed.
pub(super) fn all(f: &Fit) -> Vec<Work> {
    let mut hull = Work::new();
    planks(&mut hull, f);
    rails(&mut hull, f);
    scrolls(&mut hull, f);
    castle(&mut hull, f);
    figurehead(&mut hull, f);
    let mut aloft = Work::new();
    shrouds(&mut aloft, f);
    wings(&mut aloft, f);
    let mut deck = Work::new();
    waist(&mut deck, f);
    stow(&mut deck, f);
    vec![hull, aloft, deck]
}

/// The seams of her planking, four to a side, and her deck laid pale between
/// dark seams.
fn planks(w: &mut Work, f: &Fit) {
    let k = f.k;
    let hull = hull_canvas(f.plan);
    let [from, to] = [0.02, 0.985].map(|t| t * hull.length());
    for i in 0..4 {
        // Quarter turns run from the starboard gunwale under her to port's.
        let off = 0.105 + 0.030 * i as f32 + 0.004 * (i * i) as f32;
        for turn in [0.5 + off, 1.0 - off] {
            let turn = turn * hull.facets();
            hull.rope(w, f.seam, [[turn, from], [turn, to]], 5, 0.0035 * k);
        }
    }
    const N: usize = 5;
    let end = f.waist();
    let rows: Vec<[f32; 3]> = (0..=N)
        .map(|i| f.deck(0.02 + (end - 0.02) * i as f32 / N as f32))
        .collect();
    for pair in rows.windows(2) {
        let [a, b] =
            [pair[0], pair[1]].map(|[half, y, z]| (half * 0.93, Vec3::new(0.0, y + 0.004 * k, z)));
        let run = b.1 - a.1;
        let long = run.length() + 0.001;
        let turn = faced(run, Vec3::Y);
        w.sheet_turned(
            f.pale,
            &[[-a.0, 0.0], [a.0, 0.0], [b.0, long], [-b.0, long]],
            a.1.to_array(),
            turn,
        );
        for i in 0..5 {
            let x = (i as f32 - 2.0) * 0.33;
            let up = Vec3::Y * 0.0035 * k;
            w.strip(
                f.seam,
                [a.1 + Vec3::X * x * a.0 + up, b.1 + Vec3::X * x * b.0 + up],
                [0.005 * k, 0.006 * k],
                Vec3::Y,
            );
        }
    }
}

/// The bulwarks round her waist: a rail on turned posts.
fn rails(w: &mut Work, f: &Fit) {
    let k = f.k;
    let end = f.waist() - 0.01;
    const N: usize = 7;
    let high = Vec3::Y * 0.060 * k;
    for side in [-1.0f32, 1.0] {
        let feet: Vec<Vec3> = (0..=N)
            .map(|i| f.on_deck(side * 0.95, 0.03 + (end - 0.03) * i as f32 / N as f32))
            .collect();
        for foot in &feet {
            w.block(
                f.spar,
                [0.013 * k, 0.066 * k, 0.013 * k],
                (*foot + high * 0.48).to_array(),
            );
        }
        for pair in feet.windows(2) {
            w.strip(
                f.gilt,
                [pair[0] + high, pair[1] + high],
                [0.024 * k, 0.012 * k],
                Vec3::Y,
            );
        }
        // Shields along the rail, where shields are worn.
        if matches!(f.world, World::Fjord | World::Joust) {
            for i in 0..5 {
                let at = f.on_deck(side * 1.02, 0.20 + 0.105 * i as f32) + high * 0.45;
                let coat = f.pair[i % 2];
                let mut one = Work::new();
                one.coin(coat, [0.044 * k, 0.012 * k], [0.0; 3])
                    .coin(stock::IRON, [0.013 * k, 0.026 * k], [0.0; 3])
                    .block(
                        f.pair[1 - i % 2],
                        [0.012 * k, 0.080 * k, 0.018 * k],
                        [0.0; 3],
                    );
                w.put(&one, at, Quat::from_rotation_y(side * FRAC_PI_2));
            }
        }
    }
}

/// Gilt scrolls along her topsides, for a ship that is dressed: three to a
/// side on an adorned one and five on an ornate.
fn scrolls(w: &mut Work, f: &Fit) {
    let n = match f.ornateness {
        OrnatenessTier::Plain => return,
        OrnatenessTier::Adorned => 3,
        OrnatenessTier::Ornate => 5,
    };
    let k = f.k;
    let hull = hull_canvas(f.plan);
    // One scroll, out to the right: a wave that curls in at either end.
    let mut wave: Vec<[f32; 2]> = arc([-0.030, 0.0], 0.013, [-1.4, PI], 6);
    wave.reverse();
    wave.insert(0, [-0.030, -0.004]);
    wave.extend(
        arc([0.030, 0.0], 0.013, [PI - 1.4, TAU], 6)
            .into_iter()
            .rev(),
    );
    let mut one = Work::new();
    one.strap(f.gilt, &wave, [0.007, 0.007], 0.010, 0.0).block(
        f.gilt,
        [0.010, 0.010, 0.020],
        [0.0; 3],
    );
    for (side, base) in [(-1.0f32, 0.5f32), (1.0, 1.0)] {
        for i in 0..n {
            let run = (0.24 + 0.11 * i as f32) * hull.length();
            let turn = (base - side * 0.098) * hull.facets();
            let (at, out) = hull.at([turn, run], 0.003 * k);
            w.set(&one.scaled(k), at.to_array(), faced(Vec3::Y, out));
        }
    }
}

/// Her sterncastle: windows down its sides, a door to the waist, a rail
/// round its roof, and the gallery about the lit windows aft.
fn castle(w: &mut Work, f: &Fit) {
    let k = f.k;
    let hb = HALF_BEAM * k;
    let zs = f.plan.z(HULL_X.1);
    let long = CASTLE_L * k;
    let ys = deck_y(f.plan) + SHEER[SHEER.len() - 1] * k;
    let front = zs + long;
    let glass = Coat::new([0.09, 0.13, 0.16], 0.20);
    // Two windows a side.
    for side in [-1.0f32, 1.0] {
        let mut one = Work::new();
        one.block(f.gilt, [0.086 * k, 0.092 * k, 0.012 * k], [0.0; 3])
            .block(glass, [0.066 * k, 0.072 * k, 0.018 * k], [0.0; 3])
            .block(f.gilt, [0.006 * k, 0.074 * k, 0.022 * k], [0.0; 3])
            .block(f.gilt, [0.068 * k, 0.006 * k, 0.022 * k], [0.0; 3]);
        for z in [0.31, 0.67] {
            w.put(
                &one,
                Vec3::new(side * hb * 0.822, ys + 0.080 * k, zs + long * z),
                Quat::from_rotation_y(side * FRAC_PI_2),
            );
        }
    }
    // The door forward, under a fanlight.
    let mut door = Work::new();
    door.block(f.gilt, [0.104 * k, 0.140 * k, 0.012 * k], [0.0; 3])
        .block(
            f.seam,
            [0.084 * k, 0.126 * k, 0.018 * k],
            [0.0, -0.004 * k, 0.0],
        )
        .coin(f.gilt, [0.006 * k, 0.026 * k], [0.026 * k, -0.006 * k, 0.0]);
    w.set(&door, [0.0, ys + 0.066 * k, front + 0.001 * k], UPRIGHT);
    // The roof is a deck: seams, a rail on posts, the wheel abaft its edge.
    let top = ys + 0.1925 * k;
    let half = hb * 0.65;
    let ends = [
        zs - long * 0.025 + 0.012 * k,
        front + long * 0.025 - 0.012 * k,
    ];
    for i in 0..5 {
        let x = (i as f32 - 2.0) * half * 0.36;
        w.block(
            f.seam,
            [0.005 * k, 0.006 * k, long],
            [x, top - 0.001 * k, (ends[0] + ends[1]) / 2.0],
        );
    }
    let post = |x: f32, z: f32| Vec3::new(x, top + 0.026 * k, z);
    let e = half - 0.010 * k;
    let mut corners = vec![
        post(-e, ends[1]),
        post(-e, ends[0]),
        post(e, ends[0]),
        post(e, ends[1]),
    ];
    for x in [-1.0f32, 1.0] {
        for i in 1..4 {
            corners.push(post(x * e, ends[0] + (ends[1] - ends[0]) * i as f32 / 4.0));
        }
        corners.push(post(x * e * 0.36, ends[0]));
    }
    for p in &corners {
        w.block(f.spar, [0.011 * k, 0.064 * k, 0.011 * k], p.to_array());
    }
    for pair in corners[..4].windows(2) {
        let up = Vec3::Y * 0.034 * k;
        let lap = (pair[1] - pair[0]).normalize() * 0.010 * k;
        w.strip(
            f.gilt,
            [pair[0] + up - lap, pair[1] + up + lap],
            [0.022 * k, 0.012 * k],
            Vec3::Y,
        );
    }
    gallery(w, f, [ys, zs]);
}

/// The gallery: a frame round each lit window, a balcony under them, and
/// over the roof's edge a carved board with her world's figure.
fn gallery(w: &mut Work, f: &Fit, [ys, zs]: [f32; 2]) {
    let k = f.k;
    let hb = HALF_BEAM * k;
    let z = zs - 0.004 * k;
    let y = ys + 0.080 * k;
    let [wide, high] = [hb * 0.30, 0.060 * k];
    for i in 0..3 {
        let x = (i as f32 - 1.0) * hb * 0.48;
        for s in [-1.0f32, 1.0] {
            w.block(
                f.gilt,
                [0.011 * k, high + 0.030 * k, 0.018 * k],
                [x + s * (wide / 2.0 + 0.007 * k), y, z],
            )
            .block(
                f.gilt,
                [wide + 0.024 * k, 0.011 * k, 0.016 * k],
                [x, y + s * (high / 2.0 + 0.007 * k), z],
            );
        }
        // One slender bar down the panes: the light still comes through.
        w.block(
            f.gilt,
            [0.005 * k, high + 0.004 * k, 0.012 * k],
            [x, y, z - 0.003 * k],
        );
    }
    // The balcony on two brackets.
    let ledge = ys + 0.018 * k;
    w.block(
        f.gilt,
        [hb * 1.62, 0.014 * k, 0.052 * k],
        [0.0, ledge, zs - 0.020 * k],
    );
    for i in 0..9 {
        let x = (i as f32 - 4.0) * hb * 0.19;
        w.block(
            f.spar,
            [0.008 * k, 0.034 * k, 0.008 * k],
            [x, ledge + 0.020 * k, zs - 0.040 * k],
        );
    }
    w.block(
        f.gilt,
        [hb * 1.62, 0.009 * k, 0.014 * k],
        [0.0, ledge + 0.040 * k, zs - 0.040 * k],
    );
    // The board on the crest.
    let crest = ys + 0.186 * k;
    let arch: Vec<[f32; 2]> = (0..=10)
        .map(|i| {
            let a = PI * i as f32 / 10.0;
            [-hb * 0.66 * a.cos(), 0.118 * k * a.sin().max(0.0).powf(0.8)]
        })
        .collect();
    let back = Quat::from_rotation_y(PI);
    let at = |out: f32| Vec3::new(0.0, crest - 0.010 * k, zs - long_edge(k) - out * k);
    w.sheet_turned(f.gilt, &arch, at(0.0).to_array(), fp4(back));
    let inner: Vec<[f32; 2]> = arch
        .iter()
        .map(|p| [p[0] * 0.88, p[1] * 0.86 + 0.004 * k])
        .collect();
    w.sheet_turned(f.pair[0], &inner, at(0.004).to_array(), fp4(back));
    w.put(
        &device::figure(f.kit.mood, f.gilt, 0.042 * k),
        at(0.008) + Vec3::Y * 0.052 * k,
        back,
    );
    // It is stayed to the rail behind it.
    w.block(
        f.spar,
        [hb * 1.10, 0.012 * k, 0.040 * k],
        [0.0, crest + 0.012 * k, zs - long_edge(k) + 0.014 * k],
    );
}

/// How far aft of the transom the roof's edge stands.
fn long_edge(k: f32) -> f32 {
    CASTLE_L * 0.025 * k + 0.004 * k
}

/// What looks ahead from under her bowsprit.
fn figurehead(w: &mut Work, f: &Fit) {
    let k = f.k;
    let zb = f.plan.z(HULL_X.0);
    let yb = deck_y(f.plan) + SHEER[0] * k;
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let mut h = Work::new();
    let [strong, light] = f.pair;
    let gilt = f.gilt;
    // Her stem climbs under it, whoever it is.
    h.line(
        f.wood,
        &[v(0.0, -0.10, -0.06), v(0.0, -0.05, 0.02), v(0.0, 0.0, 0.06)],
        0.022,
    );
    match f.world {
        // An arm out of the deep, curled round a brass ball.
        World::Pirate => {
            h.line(
                strong,
                &[
                    v(0.0, -0.02, 0.05),
                    v(0.0, 0.00, 0.12),
                    v(0.0, 0.06, 0.17),
                    v(0.0, 0.12, 0.15),
                    v(0.0, 0.13, 0.10),
                    v(0.0, 0.09, 0.085),
                ],
                0.019,
            )
            .drum(
                gilt,
                [0.026, 0.036],
                [0.0, 0.082, 0.120],
                along(Vec3::X),
                0.0,
            );
            for (y, z) in [(-0.004, 0.10), (0.04, 0.166), (0.09, 0.172), (0.136, 0.135)] {
                h.drum(light, [0.010, 0.044], [0.0, y, z], along(Vec3::X), 0.0);
            }
        }
        // A swan with a gold crown.
        World::Fable => {
            let white = stock::LIME;
            h.line(
                white,
                &[
                    v(0.0, -0.01, 0.05),
                    v(0.0, 0.04, 0.13),
                    v(0.0, 0.10, 0.14),
                    v(0.0, 0.155, 0.11),
                    v(0.0, 0.175, 0.13),
                ],
                0.017,
            )
            .rod(white, [0.0, 0.180, 0.110], [0.0, 0.170, 0.165], 0.021, 0.30)
            .rod(gilt, [0.0, 0.170, 0.160], [0.0, 0.160, 0.195], 0.011, 0.6)
            .drum(
                gilt,
                [0.020, 0.018],
                [0.0, 0.207, 0.118],
                fp4(Quat::from_rotation_x(PI)),
                0.25,
            );
            for s in [-1.0f32, 1.0] {
                h.stump(
                    white,
                    [0.014, 0.115, 0.085],
                    [s * 0.036, 0.030, 0.015],
                    fp4(Quat::from_rotation_x(-0.6) * Quat::from_rotation_z(-s * 0.35)),
                    0.7,
                );
            }
        }
        // A unicorn's head, collared.
        World::Joust => {
            h.rod(light, [0.0, -0.02, 0.035], [0.0, 0.090, 0.105], 0.034, 0.35)
                .drum(
                    strong,
                    [0.031, 0.020],
                    [0.0, 0.030, 0.068],
                    along(v(0.0, 0.84, 0.54)),
                    0.0,
                )
                .rod(light, [0.0, 0.098, 0.085], [0.0, 0.066, 0.175], 0.026, 0.45)
                .rod(gilt, [0.0, 0.110, 0.115], [0.0, 0.215, 0.180], 0.009, 0.85);
            for s in [-1.0f32, 1.0] {
                h.stump(
                    light,
                    [0.012, 0.034, 0.014],
                    [s * 0.016, 0.128, 0.085],
                    UPRIGHT,
                    0.7,
                )
                .block(
                    stock::SHADE,
                    [0.006, 0.009, 0.010],
                    [s * 0.022, 0.098, 0.120],
                );
            }
            for i in 0..4 {
                let t = i as f32 / 3.0;
                h.block(
                    gilt,
                    [0.014, 0.034, 0.024],
                    [0.0, 0.025 + 0.095 * t, 0.030 + 0.048 * t],
                );
            }
        }
        // A dragon's neck, tall and thin, its tongue out.
        World::Fjord => {
            h.line(
                f.wood,
                &[
                    v(0.0, -0.01, 0.05),
                    v(0.0, 0.05, 0.13),
                    v(0.0, 0.13, 0.135),
                    v(0.0, 0.195, 0.105),
                    v(0.0, 0.215, 0.135),
                ],
                0.020,
            )
            .rod(
                f.wood,
                [0.0, 0.222, 0.115],
                [0.0, 0.206, 0.205],
                0.024,
                0.45,
            )
            .rod(f.wood, [0.0, 0.200, 0.125], [0.0, 0.176, 0.190], 0.015, 0.5)
            .strip(
                strong,
                [v(0.0, 0.194, 0.150), v(0.0, 0.196, 0.235)],
                [0.012, 0.005],
                Vec3::Y,
            );
            for (y, z) in [(0.03, 0.105), (0.09, 0.136), (0.16, 0.124)] {
                h.drum(
                    gilt,
                    [0.0225, 0.010],
                    [0.0, y, z],
                    along(v(0.0, 1.0, 0.2)),
                    0.0,
                );
            }
            for i in 0..5 {
                let t = i as f32 / 4.0;
                h.stump(
                    strong,
                    [0.008, 0.030, 0.026],
                    [0.0, 0.070 + 0.150 * t, 0.112 - 0.030 * t],
                    fp4(Quat::from_rotation_x(-1.1)),
                    0.8,
                );
            }
            for s in [-1.0f32, 1.0] {
                h.block(light, [0.006, 0.010, 0.012], [s * 0.019, 0.228, 0.140])
                    .strip(
                        gilt,
                        [v(s * 0.012, 0.236, 0.115), v(s * 0.028, 0.262, 0.070)],
                        [0.012, 0.007],
                        Vec3::Y,
                    );
            }
        }
        // A crane in flight, its wings laid back on her bows.
        World::Lacquer => {
            let white = stock::LIME;
            h.rod(white, [0.0, 0.0, 0.040], [0.0, 0.040, 0.130], 0.028, 0.5)
                .rod(white, [0.0, 0.036, 0.115], [0.0, 0.066, 0.225], 0.011, 0.1)
                .rod(white, [0.0, 0.062, 0.205], [0.0, 0.072, 0.250], 0.015, 0.3)
                .drum(strong, [0.012, 0.012], [0.0, 0.080, 0.225], UPRIGHT, 0.3)
                .rod(
                    stock::SHADE,
                    [0.0, 0.070, 0.240],
                    [0.0, 0.072, 0.300],
                    0.007,
                    0.8,
                );
            for s in [-1.0f32, 1.0] {
                for (i, a) in [0.15f32, 0.50, 0.85].into_iter().enumerate() {
                    let tip = v(
                        s * (0.10 + 0.02 * i as f32),
                        0.03 + 0.14 * a,
                        -0.10 + 0.10 * a,
                    );
                    h.strip(
                        if i == 0 { stock::SHADE } else { white },
                        [v(s * 0.012, 0.022, 0.085), tip],
                        [0.040, 0.007 + 0.002 * i as f32],
                        v(s, 0.6, 0.0),
                    );
                }
            }
        }
    }
    w.put(&h.scaled(k), Vec3::new(0.0, yb, zb), Quat::IDENTITY);
}

/// The ropes that carry her: five to a side, each on a deadeye at the rail
/// and a toggle at the net, with ratlines between the middle ones.
fn shrouds(w: &mut Work, f: &Fit) {
    let k = f.k;
    let a = RIG_DEG.to_radians();
    let mut deadeyes = Work::new();
    for y in [-0.0275, 0.0275] {
        deadeyes.drum(
            f.spar,
            [0.021 * k, 0.018 * k],
            [0.0, y * k, 0.0],
            along(Vec3::X),
            0.0,
        );
    }
    for side in [-1.0f32, 1.0] {
        let ends: Vec<[Vec3; 2]> = RIG_X
            .iter()
            .map(|&x| {
                let t = (x - HULL_X.0) / (HULL_X.1 - HULL_X.0);
                let foot = f.on_deck(side * 0.92, t) - Vec3::Y * 0.010 * k;
                let r = f.plan.radius(x) - 0.004 * k;
                let head = Vec3::new(side * r * a.cos(), r * a.sin(), f.plan.z(x));
                [foot, head]
            })
            .collect();
        for [foot, head] in &ends {
            let way = (*head - *foot).normalize();
            w.line(f.rope, &[*foot, *head], 0.0065 * k);
            w.put(
                &deadeyes,
                *foot + way * 0.1225 * k,
                Quat::from_rotation_arc(Vec3::Y, way),
            );
            w.rod(
                f.spar,
                (*head - way * 0.050 * k).to_array(),
                (*head - way * 0.008 * k).to_array(),
                0.012 * k,
                0.0,
            );
        }
        // A way up, between the second and the third.
        for i in 0..6 {
            let t = 0.28 + 0.105 * i as f32;
            let [a, b] = [ends[2], ends[3]].map(|[foot, head]| foot.lerp(head, t));
            w.line(f.rope, &[a, b], 0.0042 * k);
        }
    }
}

/// Her wing sails: ribs, the lacing on the yard and her world's figure on
/// the cloth, seen from over her.
fn wings(w: &mut Work, f: &Fit) {
    let k = f.k;
    for side in [1.0f32, -1.0] {
        let sail = wing_canvas(f.plan, side);
        let long = sail.length();
        let [strong, light] = f.pair;
        // The norse stag is as gold as the serpent on her bag.
        let mark = if f.world == World::Fjord {
            Coat::new([0.66, 0.33, 0.04], 0.75).clear_of(f.sail, light)
        } else {
            device::worn(f.kit.mood, strong.clear_of(f.sail, light), f.sail)
        };
        // Ribs from edge to edge, bent over the cloth.
        for t in [0.28, 0.58, 0.88] {
            let run = t * long;
            let fore = sail.facing(run, Vec3::Z);
            let aft = sail.facing(run, Vec3::NEG_Z);
            let top = sail.facing(run, Vec3::Y);
            sail.rope(w, f.spar, [[fore, run], [top, run]], 3, 0.006 * k);
            sail.rope(w, f.spar, [[top, run], [aft, run]], 3, 0.006 * k);
        }
        let run = 0.40 * long;
        let top = sail.facing(run, Vec3::Y);
        let table = Canvas::table(k).for_cloth(0.016);
        let b = Brush::at_table(&table);
        b.figure(f.kit.mood, mark, 0.135, [0.0; 2], 0);
        let mut figure = Work::new();
        table.hang(&mut figure);
        let place = sail.patch([top, run], Vec3::Z);
        sail.stamp(w, &figure, [0.10 * k; 2], &[place]);
        // Lacing round the yard.
        let [root, tip] = super::yard(f.plan, side);
        for i in 0..8 {
            let p = root.lerp(tip, 0.22 + 0.105 * i as f32);
            w.block_turned(
                stock::HEMP,
                [0.030 * k, 0.014 * k, 0.034 * k],
                p.to_array(),
                faced(tip - root, Vec3::Y),
            );
        }
        let patches = match f.wear {
            WearTier::Pristine => 0,
            WearTier::Worn => 1,
            WearTier::Battered => 2,
        };
        for t in [0.66f32, 0.18].into_iter().take(patches) {
            let run = t * long;
            let top = sail.facing(run, Vec3::Y);
            let b = Brush {
                canvas: &sail,
                patch: sail.patch([top, run], Vec3::Z),
            };
            b.patch([f.sail.shade(0.62), stock::LIME], [0.040, 0.036], 0.2);
        }
        sail.hang(w);
    }
}

/// What her waist always has: the hatch under its grating, bitts at the bow,
/// the wheel on the castle's roof.
fn waist(w: &mut Work, f: &Fit) {
    let k = f.k;
    let seat = f.on_deck(0.0, 0.40);
    let mut hatch = Work::new();
    for s in [-1.0f32, 1.0] {
        hatch
            .block(f.spar, [0.016, 0.030, 0.170], [s * 0.075, 0.012, 0.0])
            .block(f.spar, [0.166, 0.032, 0.016], [0.0, 0.012, s * 0.080]);
    }
    hatch.block(stock::SHADE, [0.150, 0.010, 0.160], [0.0, 0.007, 0.0]);
    for i in 0..4 {
        let x = (i as f32 - 1.5) * 0.034;
        hatch
            .block(f.pale, [0.010, 0.010, 0.156], [x, 0.018, 0.0])
            .block(f.pale, [0.144, 0.010, 0.010], [0.0, 0.020, x]);
    }
    w.put(&hatch.scaled(k), seat, Quat::IDENTITY);
    // Bitts with a turn of the mooring rope.
    let bow = f.on_deck(0.0, 0.10);
    for s in [-1.0f32, 1.0] {
        w.block(
            f.spar,
            [0.018 * k, 0.074 * k, 0.018 * k],
            (bow + Vec3::new(s * 0.034, 0.030, 0.0) * k).to_array(),
        );
    }
    w.block(
        f.spar,
        [0.110 * k, 0.016 * k, 0.016 * k],
        (bow + Vec3::new(0.0, 0.046, -0.008) * k).to_array(),
    )
    .block(
        stock::HEMP,
        [0.080 * k, 0.024 * k, 0.034 * k],
        (bow + Vec3::new(0.0, 0.022, 0.0) * k).to_array(),
    );
    // The wheel stands on the roof, at its fore edge, its helmsman behind.
    let zs = f.plan.z(HULL_X.1);
    let top = deck_y(f.plan) + (SHEER[SHEER.len() - 1] + 0.1925) * k;
    let mut wheel = Work::new();
    wheel.annulus(f.spar, [0.046, 0.010, 0.012], 10, 0.0);
    for i in 0..4 {
        let a = PI * i as f32 / 4.0 + 0.2;
        let d = Vec3::new(a.cos(), a.sin(), 0.0) * 0.066;
        wheel.rod(f.gilt, (-d).to_array(), d.to_array(), 0.0045, 0.0);
    }
    wheel.coin(f.gilt, [0.014, 0.022], [0.0; 3]);
    let at = Vec3::new(0.0, top, zs + CASTLE_L * 0.74 * k);
    w.put(&wheel.scaled(k), at + Vec3::Y * 0.082 * k, Quat::IDENTITY);
    w.block(
        f.spar,
        [0.030 * k, 0.090 * k, 0.018 * k],
        (at + Vec3::new(0.0, 0.040, 0.018) * k).to_array(),
    );
}

/// The goods of her errand, in the waist and on the castle's roof.
fn stow(w: &mut Work, f: &Fit) {
    let k = f.k;
    let [strong, light] = f.pair;
    let boards = load::Kit {
        wood: f.spar,
        pale: f.pale,
        dark: stock::SHADE,
        cloth: stock::LIME,
    };
    let zs = f.plan.z(HULL_X.1);
    let top = deck_y(f.plan) + (SHEER[SHEER.len() - 1] + 0.1925) * k;
    let roof = |x: f32, z: f32| Vec3::new(x * k, top, zs + z * CASTLE_L * k);
    let mut put = |what: Work, at: Vec3, turn: f32, by: f32| {
        w.put(
            &what.scaled(k * by),
            at - Vec3::Y * BEDDED * k,
            Quat::from_rotation_y(turn),
        );
    };
    let deck = |x: f32, t: f32| f.on_deck(x, t);
    match f.kit.errand {
        SkyErrand::Outing => {
            put(
                sky_loads::tea_table(strong, stock::LIME),
                deck(0.0, 0.60),
                0.4,
                1.0,
            );
            put(sky_loads::hamper(), deck(-0.52, 0.30), 1.2, 1.0);
            put(sky_loads::dog(strong), deck(0.0, 0.18), 0.0, 1.05);
            put(
                sky_loads::parasol([strong, light], 0.115, 0.16),
                roof(0.085, 0.30),
                0.0,
                1.0,
            );
        }
        SkyErrand::Post => {
            put(sky_loads::mail_sack(strong), deck(-0.42, 0.60), PI, 1.1);
            put(sky_loads::mail_sack(light), deck(0.10, 0.63), 2.6, 1.0);
            put(sky_loads::parcels(strong), deck(0.52, 0.32), 1.3, 1.0);
            put(sky_loads::parcels(light), roof(-0.075, 0.32), PI, 0.8);
        }
        SkyErrand::Survey => {
            put(sky_loads::telescope(f.spar), deck(0.0, 0.20), 0.0, 1.1);
            put(sky_loads::armillary(f.spar), roof(-0.070, 0.32), 0.5, 1.0);
            put(sky_loads::charts(f.spar), deck(0.50, 0.60), 0.0, 1.0);
            put(load::chest(&boards), deck(-0.46, 0.60), FRAC_PI_2, 0.8);
        }
        SkyErrand::Freight => {
            put(load::barrel(&boards), deck(-0.50, 0.58), 0.0, 0.95);
            put(load::barrel(&boards), deck(-0.42, 0.24), 0.5, 0.85);
            put(load::crate_of_fruit(&boards), deck(0.46, 0.58), 0.2, 0.95);
            put(load::chest(&boards), deck(0.50, 0.32), FRAC_PI_2, 0.8);
            put(load::goose(), roof(0.075, 0.32), 0.4, 0.9);
        }
        SkyErrand::Idle => {
            put(sky_loads::cat_bed(strong), deck(0.0, 0.62), 0.3, 0.95);
            put(ropework::coil(0.060, 1.0), deck(-0.55, 0.30), 0.0, 1.0);
            put(ropework::coil(0.050, 1.0), deck(0.55, 0.32), 0.7, 1.0);
            put(load::herbs(0.10), roof(-0.080, 0.30), 0.4, 0.9);
        }
    }
}

/// The housings of the lanterns she burns: the great one over her stern and
/// the small one at her bow. `at` are their lit middles.
pub(super) fn lamps(f: &Fit, at: [Vec3; 2]) -> Work {
    let mut w = Work::new();
    let coats = [stock::IRON, stock::BRASS, stock::LIME];
    for (at, by) in at.into_iter().zip([1.45, 1.25]) {
        w.put(
            &lamp::housing(f.kit.mood, coats).scaled(by * f.k),
            at,
            Quat::IDENTITY,
        );
        // What holds the glass, under it and over it.
        for y in [-0.040f32, 0.016] {
            let from = at + Vec3::Y * y * f.k;
            w.line(
                stock::BRASS,
                &[from, from + Vec3::Y * 0.024 * f.k],
                0.008 * f.k,
            );
        }
    }
    w
}
