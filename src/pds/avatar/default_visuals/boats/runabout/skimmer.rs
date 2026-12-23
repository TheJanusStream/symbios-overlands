//! The neon skimmer (#1372): the runabout of the five neon themes. The same
//! planing hull on a finer entry, painted in the scheme, with two turned
//! thruster pods bedded into her transom quarters - the legacy stack-thruster
//! read - whose nozzles glow in the seed's accent, and a lit rub rail. Her
//! glow is GEOMETRY, on every skimmer: the particle aura stays the boat
//! family's Wake, because a thruster plume fired downward is an airship's.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::pds::avatar::default_visuals::lights;
use crate::pds::generator::Generator;
use crate::seeded_defaults::OrnatenessTier;

use super::super::super::common::quat_x;
use super::super::super::craftwork::machine_loads::{band, dimmed, pane};
use super::super::super::craftwork::{Coat, Work, along, device, faced, fp4, stock};
use super::super::RunaboutColours;
use super::super::profile::{FinlessForm, HullProfile};
use super::dressing::{Hatch, wear_ladder};
use super::hull::{
    CHINE, DECK_CROWN, HULL_HOLLOW, UPRIGHT, bench, cockpit_sole, deck_run, line, panel, skin,
    sweep, topsides_at, turned, underbody, windscreen,
};
use super::stowage::{Berths, stow};
use super::trim::{self, on_deck};
use super::{Dress, FALLING, Fit, Launch, LaunchForm, Pens};

/// The skimmer's plan form: the launch's wide transom, a longer finer entry.
const PLAN: &[(f32, f32)] = &[
    (-0.500, 0.96),
    (-0.380, 1.00),
    (-0.200, 1.00),
    (-0.040, 0.97),
    (0.100, 0.88),
    (0.220, 0.72),
    (0.320, 0.54),
    (0.400, 0.36),
    (0.460, 0.20),
    (0.500, 0.05),
];

pub(super) struct Skimmer;

const FORM: LaunchForm = LaunchForm {
    plan: PLAN,
    planing: FinlessForm {
        beam: 1.20,
        freeboard: 0.56,
        bow_rise: 0.90,
        stern_rise: 0.0,
        section: 0.58,
        allowance: 0.034,
        sheer: FALLING,
    },
    screen: 0.040,
    cockpit_aft: -0.230,
};

/// A pod's length and radius as fractions of the overall length.
const POD_LEN: f32 = 0.25;
const POD_R: f32 = 0.036;

/// Where a pod sits: its centre and its half-length.
struct Pod {
    at: [f32; 3],
    half: f32,
}

/// A turned thruster nacelle on `side`, bedded into the topsides at the
/// transom quarter and standing aft past the transom, with a lit nozzle puck
/// let half into its after end.
fn pod(kids: &mut Vec<Generator>, hull: &HullProfile, c: &RunaboutColours, side: f32) -> Pod {
    let l = hull.loa;
    let (length, r) = (l * POD_LEN, l * POD_R);
    let zc = hull.transom_z() + length * 0.20;
    let hb = hull.half_beam_at(zc);
    let y = hull.sheer_z(zc) - hb * hull.section * CHINE * 0.55;
    let x = side * (hb * (1.0 - 0.55 * (1.0 - CHINE)) - r * 0.15);
    // The lathe's +y is laid to run AFT.
    let lay = quat_x(-FRAC_PI_2);
    let h = length * 0.5;
    kids.push(turned(
        &[
            (r * 0.30, -h),
            (r * 0.80, -h * 0.70),
            (r, -h * 0.30),
            (r, h * 0.55),
            (r * 0.84, h),
        ],
        16,
        true,
        &c.pod,
        [x, y, zc],
        lay,
        0.0,
    ));
    let nozzle = turned(
        &[(r * 0.70, h - l * 0.006), (r * 0.70, h + l * 0.004)],
        16,
        false,
        &c.glow,
        [x, y, zc],
        lay,
        0.0,
    );
    // A glow astern from each nozzle's mouth (#1925): her tail lights, the
    // colour her thrusters burn.
    kids.push(lights::running_at(nozzle, [x, y, zc - h]));
    Pod {
        at: [x, y, zc],
        half: h,
    }
}

impl Launch for Skimmer {
    fn form(&self) -> &'static LaunchForm {
        &FORM
    }

    fn build(&self, kids: &mut Vec<Generator>, w: &mut Pens, f: &Fit) {
        let (hull, c, p, k) = (f.hull, f.c, f.p, f.k);
        let ornateness = f.ctx.ornateness;
        let l = hull.loa;
        let v = Vec3::new;
        let cockpit = FORM.cockpit(hull);
        let (za, zf) = cockpit;
        skin(kids, hull, c, 0.0, HULL_HOLLOW);
        underbody(kids, hull, &c.antifoul, &c.bronze, 0.0, false);
        kids.push(deck_run(hull, zf, hull.stem_z() - l * 0.004, &c.deck, 0.0));
        kids.push(deck_run(hull, hull.transom_z(), za, &c.deck, 0.0));
        let sole_y = cockpit_sole(kids, hull, c, cockpit);
        let seat = bench(
            kids,
            hull,
            c,
            zf - l * 0.080,
            l * 0.070,
            sole_y,
            l * 0.045,
            l * 0.080,
            0.45,
        );
        let hides = [p.hide, p.hide.shade(1.35)];
        seat.pleat(&mut w.cabin, hides, dimmed(p.glow, 0.5), 8);
        // A console between two seats, its lever and its lit gate.
        let mid = seat.seat;
        w.cabin
            .block(
                stock::SHADE,
                [0.062 * k, 0.062 * k, 0.190 * k],
                [0.0, mid.y + 0.022 * k, mid.z + 0.020 * k],
            )
            .block(
                p.glow,
                [0.012 * k, 0.006, 0.090 * k],
                [-0.014 * k, mid.y + 0.053 * k, mid.z + 0.050 * k],
            )
            .bar(
                p.bright,
                [0.012 * k, mid.y + 0.050 * k, mid.z + 0.040 * k],
                [0.012 * k, mid.y + 0.112 * k, mid.z + 0.022 * k],
                0.010 * k,
            )
            .coin(
                p.accent,
                [0.014 * k, 0.026 * k],
                [0.012 * k, mid.y + 0.116 * k, mid.z + 0.022 * k],
            );
        let screen = [zf + l * 0.005, l * 0.055, l * 0.060, 0.90];
        windscreen(
            kids, hull, c, screen[0], screen[1], screen[2], screen[3], false,
        );
        trim::visor(&mut w.trim, &trim::screen_at(hull, screen));
        self.dash(w, f, zf);
        trim::bulkhead(&mut w.cabin, stock::SHADE, hull, za - 0.004 * k);
        trim::coaming(&mut w.cabin, stock::SHADE, f, cockpit, 0.013 * k, true);
        let pods = [pod(kids, hull, c, -1.0), pod(kids, hull, c, 1.0)];
        for p in &pods {
            nacelle(&mut w.trim, f, p);
        }
        // An engine deck over the pods' roots: a low hatch aft.
        let hz = (hull.transom_z() + za) * 0.5;
        let hatch_len = (za - hull.transom_z()) * 0.62;
        let hw = hull.half_beam_at(hz) * 1.2;
        let hy = hull.sheer_z(hz) + hull.half_beam_at(hz) * DECK_CROWN * 0.6 + l * 0.004;
        kids.push(panel(
            [hw, l * 0.022, hatch_len],
            &c.hatch,
            [0.0, hy, hz],
            UPRIGHT,
            l * 0.03,
        ));
        let top = hy + l * 0.011;
        // Its cooling slots, lit from below, and four latches.
        for side in [-1.0f32, 1.0] {
            for i in 0..6 {
                let z = hz + (i as f32 - 2.5) * 0.034 * k;
                let at = v(side * hw * 0.27, top, z);
                w.trim
                    .block_turned(
                        stock::SHADE,
                        [hw * 0.30, 0.006, 0.018 * k],
                        at.to_array(),
                        trim::yawed(side * 0.30),
                    )
                    .block_turned(
                        dimmed(p.glow, 0.5),
                        [hw * 0.27, 0.0085, 0.005 * k],
                        at.to_array(),
                        trim::yawed(side * 0.30),
                    );
            }
            for e in [-0.38f32, 0.38] {
                w.trim.block(
                    p.bright,
                    [0.018 * k, 0.010, 0.030 * k],
                    [side * hw * 0.44, top, hz + e * hatch_len],
                );
            }
        }
        lines(w, f, cockpit);
        match f.kit.dress {
            Dress::Shark => shark(w, f),
            Dress::Deep => deep(w, f, za),
            Dress::Rocket => rocket(w, f, zf),
        }
        let r = l * POD_R;
        if ornateness != OrnatenessTier::Plain {
            // A swept tail fin on each pod, its after edge lit.
            for p in &pods {
                let [x, y, zc] = p.at;
                let fin = [
                    ([x, y + r * 0.5, zc + p.half * 0.05], l * 0.024),
                    ([x, y + r + l * 0.050, zc + p.half * 0.80], l * 0.012),
                ];
                kids.push(sweep(&fin, 8, [0.30, 1.0, 1.0], [0.0, 1.0], &c.pod, 0.0));
                let edge = [
                    v(x, y + r * 0.8, zc - p.half * 0.05),
                    v(x, y + r + l * 0.052, zc + p.half * 0.80 - l * 0.012),
                ];
                w.trim.bar(
                    dimmed(f.p.glow, 0.7),
                    edge[0].to_array(),
                    edge[1].to_array(),
                    0.010 * k,
                );
            }
        }
        if ornateness == OrnatenessTier::Ornate {
            // An arch over the cockpit's after end, with a lit bar across it.
            let z = za + l * 0.02;
            let hb = hull.half_beam_at(z) * 0.96;
            let y = hull.sheer_z(z);
            let h = l * 0.16;
            let t = l * 0.010;
            kids.push(line(
                &[
                    ([-hb, y - l * 0.004, z], t),
                    ([-hb * 0.85, y + h, z - l * 0.03], t),
                    ([0.0, y + h + l * 0.012, z - l * 0.045], t),
                    ([hb * 0.85, y + h, z - l * 0.03], t),
                    ([hb, y - l * 0.004, z], t),
                ],
                8,
                &c.pod,
            ));
            kids.push(line(
                &[
                    ([-hb * 0.6, y + h + l * 0.004, z - l * 0.040], l * 0.006),
                    ([hb * 0.6, y + h + l * 0.004, z - l * 0.040], l * 0.006),
                ],
                6,
                &c.glow,
            ));
            aerials(&mut w.trim, f, v(hb * 0.85, y + h, z - l * 0.03));
        }
        let hatch = Hatch {
            z: hz,
            len: hatch_len,
            top: hull.sheer_z(hz) + l * 0.02,
        };
        let tarped = wear_ladder(kids, w, f, cockpit, &hatch);
        // A tarp falls away to both sides of its middle.
        let low = |by: f32| if tarped > top { tarped - by * k } else { top };
        let (pad, bed) = (low(0.022), low(0.018));
        let hb = hull.half_beam_at(za);
        // The floor abaft the seats is her luggage well.
        let well = |x: f32| v(x * hb, sole_y + 0.004 * k, za + 0.055 * l);
        let long = 0.26 * hb;
        stow(
            &mut w.goods,
            f,
            &Berths {
                pad: [v(-0.32 * hb, pad, hz), v(0.20 * hb, pad, hz)],
                seats: [well(-0.36), well(0.36)],
                mate: seat.seat + v(0.42 * hb, 0.004 * k, 0.012 * k),
                long: [v(long, bed, hz - hatch_len * 0.32), seat.crest(long)],
            },
        );
    }
}

impl Skimmer {
    /// Her dash: a dark wall with two screens, a round scope between them,
    /// and a yoke for a wheel.
    fn dash(&self, w: &mut Pens, f: &Fit, zf: f32) {
        let (hull, p, k) = (f.hull, f.p, f.k);
        let (hb, sheer) = (hull.half_beam_at(zf), hull.sheer_z(zf));
        let t = &mut w.cabin;
        trim::bulkhead(t, stock::SHADE, hull, zf + 0.004 * k);
        let z = zf - 0.006 * k;
        let y = sheer - 0.004 * k;
        for (x, wide, by) in [(-0.40f32, 0.22f32, 0.55f32), (0.42, 0.30, 0.40)] {
            let at = [x * hb, y, z];
            t.block(p.bright, [(wide * hb) + 0.012, 0.062 * k, 0.010], at)
                .block(dimmed(p.glow, by), [wide * hb, 0.050 * k, 0.014], at);
            for i in 0..4 {
                let long = wide * hb * (0.35 + 0.45 * ((i * 7 % 5) as f32 / 5.0));
                t.block(
                    stock::SHADE,
                    [long, 0.005 * k, 0.018],
                    [
                        x * hb - (wide * hb - long) * 0.35,
                        y + (0.016 - 0.011 * i as f32) * k,
                        z,
                    ],
                );
            }
        }
        t.coin(p.bright, [0.040 * k, 0.012], [0.0, y + 0.012 * k, z])
            .coin(stock::SHADE, [0.034 * k, 0.016], [0.0, y + 0.012 * k, z]);
        let mut scope = Work::new();
        scope
            .annulus(dimmed(p.glow, 0.7), [0.022 * k, 0.004 * k, 0.020], 10, 0.0)
            .bar(
                p.glow,
                [0.0, 0.0, -0.009],
                [0.016 * k, 0.022 * k, -0.009],
                0.004 * k,
            );
        t.put(&scope, Vec3::new(0.0, y + 0.012 * k, z), Quat::IDENTITY);
        // The yoke, on the port side.
        let c = Vec3::new(-0.40 * hb, sheer + 0.012 * k, zf - 0.090 * k);
        t.rod(
            p.bright,
            [c.x, y - 0.010 * k, zf],
            c.to_array(),
            0.009 * k,
            0.0,
        )
        .block(
            stock::SHADE,
            [0.110 * k, 0.018 * k, 0.018 * k],
            c.to_array(),
        );
        for side in [-1.0f32, 1.0] {
            t.rod(
                stock::SHADE,
                (c + Vec3::new(side * 0.052, -0.012, 0.0) * k).to_array(),
                (c + Vec3::new(side * 0.066, 0.048, -0.010) * k).to_array(),
                0.011 * k,
                0.0,
            )
            .block(
                p.glow,
                [0.010 * k, 0.010 * k, 0.010 * k],
                (c + Vec3::new(side * 0.064, 0.052, -0.012) * k).to_array(),
            );
        }
    }
}

/// What makes a nacelle an engine: a ring and a fan in its mouth, two bands
/// round it, and petals round its nozzle.
fn nacelle(w: &mut Work, f: &Fit, pod: &Pod) {
    let (p, k) = (f.p, f.k);
    let metal = Coat::like(&f.c.pod);
    let r = f.hull.loa * POD_R;
    let [x, y, zc] = pod.at;
    let at = |z: f32| Vec3::new(x, y, zc + z * pod.half);
    let mut petal = Work::new();
    petal.stump(
        metal.shade(0.45),
        [r * 0.62, 0.052 * k, 0.010 * k],
        [0.0, 0.0, 0.0],
        fp4(Quat::from_rotation_x(-0.16)),
        0.25,
    );
    let mut nozzle = Work::new();
    for i in 0..8 {
        let a = TAU * i as f32 / 8.0;
        // Round the axis that looks aft, each leaning in.
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        let turn = Quat::from_mat3(&bevy::math::Mat3::from_cols(
            (-Vec3::Z).cross(out),
            -Vec3::Z,
            out,
        ));
        nozzle.put(&petal, out * r * 0.86 - Vec3::Z * 0.004 * k, turn);
    }
    // The ring they are hinged on.
    nozzle.annulus(
        metal.shade(0.45),
        [r * 0.93, r * 0.16, 0.040 * k],
        12,
        0.014 * k,
    );
    w.put(&nozzle, at(-1.0), Quat::IDENTITY);
    for (z, coat, wide) in [
        (-0.55f32, p.accent, 0.020f32),
        (0.30, metal.shade(0.45), 0.012),
    ] {
        w.drum(
            coat,
            [r * 1.09 + 0.002, wide * k],
            at(z).to_array(),
            along(Vec3::Z),
            0.0,
        );
    }
    // The spinner, where the air goes in.
    w.drum(
        p.accent,
        [r * 0.40, 0.050 * k],
        (at(1.0) + Vec3::Z * 0.012 * k).to_array(),
        along(Vec3::Z),
        0.75,
    );
}

/// Lines of light down her foredeck, two and an arrow, and joints between
/// the panels she is built of.
fn lines(w: &mut Pens, f: &Fit, (za, zf): (f32, f32)) {
    let (hull, p, k) = (f.hull, f.p, f.k);
    let l = hull.loa;
    let t = &mut w.trim;
    let lit = dimmed(p.glow, 0.7);
    for side in [-1.0f32, 1.0] {
        trim::margin(
            t,
            lit,
            hull,
            side * 0.80,
            [zf + 0.03 * l, 0.455 * l],
            [0.010 * k, 0.008],
            9,
        );
        trim::margin(
            t,
            lit,
            hull,
            side * 0.82,
            [hull.transom_z() + 0.012 * l, za - 0.010 * l],
            [0.010 * k, 0.008],
            2,
        );
    }
    for z in [0.105f32, 0.215, 0.325] {
        let hb = hull.half_beam_at(z * l);
        let run: Vec<(Vec3, Vec3)> = (0..=8)
            .map(|i| {
                let x = i as f32 / 4.0 - 1.0;
                // Swept back to the sides, as everything on her is.
                on_deck(hull, z * l - 0.05 * l * x.abs(), x * 0.76 * hb)
            })
            .collect();
        band(t, stock::SHADE, &run, [0.006 * k, 0.006]);
    }
    trim::cleats(t, f, &[0.400 * l, -0.47 * l], 0.55);
    // The figure of her owner's world, lit, before the screen.
    let figure = device::figure(f.kit.mood, p.glow, 0.052 * k);
    if f.kit.dress != Dress::Rocket {
        trim::inlaid(
            t,
            hull,
            (&figure, stock::SHADE, 0.062 * k),
            0.155 * l,
            0.013 * k,
        );
    }
}

/// A shark: teeth under the lip of her bow, eyes on top of it, gills down
/// her flanks and a fin on her back.
fn shark(w: &mut Pens, f: &Fit) {
    let (hull, p, k) = (f.hull, f.p, f.k);
    let l = hull.loa;
    let t = &mut w.skin;
    let white = stock::LIME.shade(1.15);
    for side in [-1.0f32, 1.0] {
        let on = |z: f32, s: f32| Vec3::from(topsides_at(hull, z * l, side, s, 0.0));
        let looks = |z: f32| {
            (on(z + 0.01, 0.4) - on(z - 0.01, 0.4))
                .cross(on(z, 0.6) - on(z, 0.2))
                .normalize()
                * side
        };
        // The mouth, in four flats: a dark gape that runs aft into a grin.
        let gape = [
            (0.485f32, 0.34f32, 0.80f32),
            (0.445, 0.30, 0.92),
            (0.395, 0.28, 0.94),
            (0.340, 0.24, 0.80),
            (0.285, 0.16, 0.34),
        ];
        for pair in gape.windows(2) {
            let [(z0, a0, b0), (z1, a1, b1)] = [pair[0], pair[1]];
            let c = [on(z0, b0), on(z1, b1), on(z1, a1), on(z0, a0)];
            let out = looks((z0 + z1) / 2.0);
            pane(t, Coat::new([0.24, 0.018, 0.022], 0.7), &c, out, 0.007 * k);
            // Two teeth above and two below in each.
            for j in 0..2 {
                let at = |q: f32, lower: f32| {
                    let z = z0 + (z1 - z0) * q;
                    let (a, b) = (a0 + (a1 - a0) * q, b0 + (b1 - b0) * q);
                    on(z, a + (b - a) * lower)
                };
                let (q0, q1) = (j as f32 * 0.5 + 0.02, j as f32 * 0.5 + 0.48);
                let m = (q0 + q1) / 2.0;
                let upper = [at(q0, 0.0), at(q1, 0.0), at(m, 0.62)];
                let lower = [at(q1 - 0.1, 1.0), at(q0 + 0.1, 1.0), at(m + 0.04, 0.55)];
                pane(t, white, &upper, out, 0.0088 * k);
                pane(t, white, &lower, out, 0.0100 * k);
            }
        }
        // Gills.
        for i in 0..3 {
            let z = 0.145 - 0.030 * i as f32;
            let run = [
                (on(z, 0.18), looks(z)),
                (on(z - 0.012, 0.50), looks(z)),
                (on(z - 0.008, 0.86), looks(z)),
            ];
            band(t, stock::SHADE, &run, [0.014 * k, 0.010 * k]);
        }
        // An eye that looks forward and a little at whoever looks at her.
        let z = 0.300 * l;
        let (at, out) = on_deck(hull, z, side * 0.56 * hull.half_beam_at(z));
        eye(
            t,
            f,
            at,
            (out + Vec3::Z * 0.35 + Vec3::X * side * 0.25).normalize(),
            side,
            false,
        );
    }
    // The fin, on the after end of her engine deck.
    let z = hull.transom_z();
    let y = on_deck(hull, z + 0.05 * l, 0.0).0.y - 0.004;
    let h = 0.140 * l;
    let outline = [
        [0.016 * l, 0.0],
        [0.128 * l, 0.0],
        [0.104 * l, h * 0.42],
        [0.058 * l, h * 0.84],
        [0.008 * l, h],
        [0.024 * l, h * 0.55],
    ];
    // Its tip in the colour of her lines, for whoever follows her.
    let tip = [
        outline[3],
        outline[4],
        [0.0155 * l, h * 0.78],
        [0.066 * l, h * 0.76],
    ];
    for x in [-0.0105f32, 0.0105] {
        t.sheet_turned(
            p.accent,
            &tip.map(|[a, b]| [-a, b]),
            [x * k, y, z],
            faced(Vec3::Y, Vec3::X),
        );
    }
    for x in [-0.008f32, 0.008] {
        t.sheet_turned(
            p.hull,
            &outline.map(|[a, b]| [-a, b]),
            [x * k, y, z],
            faced(Vec3::Y, Vec3::X),
        );
    }
    let lead = |i: usize| Vec3::new(0.0, y + outline[i][1], z + outline[i][0]);
    for (i, j) in [(1usize, 2usize), (2, 3), (3, 4), (4, 5), (5, 0)] {
        let coat = if i == 3 { p.accent } else { p.hull };
        t.bar(coat, lead(i).to_array(), lead(j).to_array(), 0.018 * k);
    }
    // And one on either flank, swept aft, which is what makes a shark of a
    // boat for whoever sees her from behind.
    for side in [-1.0f32, 1.0] {
        let root = Vec3::from(topsides_at(hull, 0.070 * l, side, 0.36, 0.0));
        let flat = (Vec3::Y + Vec3::X * side * 0.18).normalize();
        let turn = faced(Vec3::X * side, flat);
        // Told as `[ahead, outboard]` of its root, and the sheet's own first
        // axis looks ahead on the one side and aft on the other.
        let cut = |fin: &[[f32; 2]]| -> Vec<[f32; 2]> {
            let turned = fin.iter().map(|&[z, x]| [side * z * l, x * l]);
            turned.collect()
        };
        let fin = cut(&[
            [0.050, -0.015],
            [0.030, 0.040],
            [-0.018, 0.078],
            [-0.064, 0.100],
            [-0.048, 0.058],
            [-0.046, 0.018],
            [-0.056, -0.015],
        ]);
        let tip = cut(&[
            [-0.018, 0.078],
            [-0.064, 0.100],
            [-0.0555, 0.078],
            [-0.0515, 0.067],
        ]);
        for e in [-1.0f32, 1.0] {
            let off = |by: f32| (root + flat * e * by * k).to_array();
            t.sheet_turned(p.hull, &fin, off(0.0035), turn)
                .sheet_turned(p.accent, &tip, off(0.0055), turn);
        }
        let out = Vec3::X * side - Vec3::Y * 0.18;
        let rib = [
            root - out * 0.020 * l,
            root + (out * 0.090 - Vec3::Z * 0.044) * l,
        ];
        t.bar(p.hull, rib[0].to_array(), rib[1].to_array(), 0.006 * k);
    }
}

/// An eye standing out of the skin at `at`, looking along `way`: a ball
/// painted white with its lid half down, or lit with a slit in it.
fn eye(w: &mut Work, f: &Fit, at: Vec3, way: Vec3, side: f32, slit: bool) {
    let (p, k) = (f.p, f.k);
    let r = 0.066 * k;
    let turn = Quat::from_mat3(&{
        let up = Vec3::Y.reject_from(way).normalize_or(Vec3::Y);
        bevy::math::Mat3::from_cols(up.cross(way), up, way)
    });
    let mut e = Work::new();
    let ball = if slit {
        dimmed(p.glow, 0.7)
    } else {
        stock::LIME.shade(1.15)
    };
    e.drum(
        p.hull,
        [r * 1.16, r * 0.90],
        [0.0, 0.0, -r * 0.25],
        along(Vec3::Z),
        0.10,
    )
    .drum(
        ball,
        [r, r * 0.60],
        [0.0, 0.0, r * 0.34],
        along(Vec3::Z),
        0.35,
    );
    if slit {
        e.block(
            stock::SHADE,
            [r * 0.20, r * 1.16, 0.010],
            [0.0, 0.0, r * 0.64],
        );
    } else {
        e.coin(
            stock::SHADE,
            [r * 0.34, 0.022],
            [-side * r * 0.10, r * 0.02, r * 0.64 - 0.005],
        )
        .block(
            stock::LIME.shade(1.15),
            [r * 0.16, r * 0.16, 0.018],
            [-side * r * 0.10 + r * 0.12, r * 0.14, r * 0.645],
        )
        // The lid comes down to the nose: she means it.
        .block_turned(
            p.hull.shade(0.8),
            [r * 1.78, r * 0.50, r * 0.52],
            [0.0, r * 0.60, r * 0.42],
            fp4(Quat::from_rotation_z(side * 0.32)),
        );
    }
    w.put(&e, at, turn);
}

/// Something from the deep: slit eyes that are lit, spots in rows down her
/// back, and a whip of a tail with a lamp at its end.
fn deep(w: &mut Pens, f: &Fit, za: f32) {
    let (hull, p, k) = (f.hull, f.p, f.k);
    let l = hull.loa;
    let t = &mut w.skin;
    for side in [-1.0f32, 1.0] {
        let z = 0.285 * l;
        let (at, out) = on_deck(hull, z, side * 0.62 * hull.half_beam_at(z));
        eye(
            t,
            f,
            at,
            (out * 0.9 + Vec3::X * side * 0.55 + Vec3::Z * 0.35).normalize(),
            side,
            true,
        );
        for i in 0..9 {
            let z = (0.415 - 0.034 * i as f32) * l;
            let (at, out) = on_deck(hull, z, side * 0.34 * hull.half_beam_at(z));
            let r = (0.010 + 0.0014 * i as f32) * k;
            if i % 3 != 2 {
                t.drum(
                    dimmed(p.glow, 0.8),
                    [r, 0.010],
                    at.to_array(),
                    along(out),
                    0.3,
                );
            } else {
                t.drum(
                    stock::SHADE,
                    [r * 1.5, 0.008],
                    at.to_array(),
                    along(out),
                    0.0,
                )
                .drum(
                    dimmed(p.glow, 0.8),
                    [r * 0.7, 0.014],
                    at.to_array(),
                    along(out),
                    0.0,
                );
            }
        }
        // Feelers at her lip.
        let root = Vec3::from(topsides_at(hull, 0.47 * l, side, 0.10, 0.0));
        let path = [
            root,
            root + Vec3::new(side * 0.050, 0.050, 0.030) * k,
            root + Vec3::new(side * 0.110, 0.060, -0.030) * k,
            root + Vec3::new(side * 0.150, 0.020, -0.110) * k,
        ];
        for (i, pair) in path.windows(2).enumerate() {
            t.rod(
                p.hull,
                pair[0].to_array(),
                pair[1].to_array(),
                (0.012 - 0.003 * i as f32) * k,
                0.25,
            );
        }
        // Slits down her flanks.
        for i in 0..4 {
            let z = (za / l + 0.36 - 0.028 * i as f32) * l;
            let on = |s: f32| Vec3::from(topsides_at(hull, z - 0.02 * l * s, side, s, 0.0));
            let out = Vec3::new(side, -0.35, 0.0);
            band(
                t,
                dimmed(p.glow, 0.5),
                &[(on(0.42), out), (on(0.86), out)],
                [0.010 * k, 0.010 * k],
            );
        }
    }
    // The tail.
    let z = hull.transom_z();
    let root = Vec3::new(0.0, hull.sheer_z(z) + 0.010 * k, z + 0.030 * l);
    let tail: Vec<Vec3> = (0..=7)
        .map(|i| {
            let s = i as f32 / 7.0;
            let a = s * PI * 1.15;
            root + Vec3::new(
                0.030 * (s * 5.0).sin(),
                0.36 * s * (0.6 + 0.4 * a.sin().max(0.0)),
                -0.21 * a.sin() - 0.10 * s,
            ) * k
        })
        .collect();
    for (i, pair) in tail.windows(2).enumerate() {
        t.rod(
            p.hull,
            pair[0].to_array(),
            pair[1].to_array(),
            (0.030 - 0.0034 * i as f32) * k,
            0.12,
        );
    }
    let tip = tail[7];
    for (e, turn) in [(1.0f32, 0.0f32), (-1.0, PI)] {
        t.drum(
            p.glow,
            [0.026 * k, 0.030 * k],
            (tip + Vec3::Y * e * 0.014 * k).to_array(),
            fp4(Quat::from_rotation_x(turn)),
            0.5,
        );
    }
}

/// A boat that has seen a launch pad: a chequered band across her foredeck,
/// a pair of stripes to her bow, and a round hatch with her figure on it.
fn rocket(w: &mut Pens, f: &Fit, zf: f32) {
    let (hull, p, k) = (f.hull, f.p, f.k);
    let l = hull.loa;
    let t = &mut w.skin;
    let pale = stock::LIME.clear_of(p.deck, stock::SHADE);
    let dark = if pale == stock::LIME {
        stock::SHADE
    } else {
        p.accent
    };
    let [z0, step] = [0.262 * l, 0.034 * l];
    for row in 0..2 {
        for i in 0..10 {
            let corner = |a: f32, b: f32| {
                let z = z0 + step * (row as f32 + b);
                let x = (i as f32 + a) / 5.0 - 1.0;
                on_deck(hull, z, x * 0.76 * hull.half_beam_at(z)).0
            };
            let c = [
                corner(0.0, 0.0),
                corner(1.0, 0.0),
                corner(1.0, 1.0),
                corner(0.0, 1.0),
            ];
            let coat = if (row + i) % 2 == 0 { pale } else { dark };
            pane(t, coat, &c, Vec3::Y, 0.004 * k);
        }
    }
    for side in [-1.0f32, 1.0] {
        trim::deck_line(
            t,
            p.accent,
            hull,
            side * 0.034 * k,
            [z0 + 2.2 * step, 0.482 * l],
            [0.034 * k, 0.009],
            4,
        );
    }
    let (at, out) = on_deck(hull, zf + 0.115 * l, 0.0);
    t.drum(
        p.bright,
        [0.090 * k, 0.018 * k],
        at.to_array(),
        along(out),
        0.05,
    )
    .drum(
        p.hull,
        [0.076 * k, 0.026 * k],
        at.to_array(),
        along(out),
        0.05,
    );
    for i in 0..8 {
        let a = TAU * i as f32 / 8.0;
        let off = Vec3::new(a.cos(), 0.0, a.sin()) * 0.083 * k;
        t.block(
            stock::SHADE,
            [0.010 * k, 0.024 * k, 0.010 * k],
            (at + off).to_array(),
        );
    }
    let figure = device::figure(f.kit.mood, p.glow, 0.056 * k);
    trim::inlaid(
        t,
        hull,
        (&figure, p.hull, 0.066 * k),
        zf + 0.115 * l,
        0.017 * k,
    );
}

/// Two whips and a small dish on the arch's shoulder.
fn aerials(w: &mut Work, f: &Fit, at: Vec3) {
    let (p, k) = (f.p, f.k);
    let v = Vec3::new;
    for (x, h) in [(-0.02f32, 0.20f32), (-0.07, 0.13)] {
        let foot = at + v(x, 0.0, 0.0) * k;
        w.bar(
            p.bright,
            (foot - Vec3::Y * 0.004).to_array(),
            (foot + v(0.0, h, -h * 0.35) * k).to_array(),
            0.007 * k,
        )
        .block(
            p.glow,
            [0.013 * k; 3],
            (foot + v(0.0, h, -h * 0.35) * k).to_array(),
        );
    }
    let foot = v(-at.x, at.y, at.z) + v(0.03, 0.0, 0.0) * k;
    let face = v(-0.3, 0.45, 0.85).normalize();
    let mid = foot + Vec3::Y * 0.050 * k;
    w.bar(p.bright, foot.to_array(), mid.to_array(), 0.012 * k)
        .drum(
            stock::LIME,
            [0.052 * k, 0.022 * k],
            mid.to_array(),
            along(-face),
            0.55,
        )
        .bar(
            p.bright,
            mid.to_array(),
            (mid + face * 0.050 * k).to_array(),
            0.007 * k,
        );
}
