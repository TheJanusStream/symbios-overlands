//! The power catamaran (#1372): SportsRec's runabout, and where the legacy
//! catamaran survives. Two sweeps of ONE demihull profile, a crowned bridge
//! deck whose flat underside is the tunnel roof, stopping short so her two
//! bows stand forward as separate points - the cat read from the chase
//! camera - a centre console, a helm seat, and twin outboards on the
//! transoms with their legs in the water.

use std::f32::consts::TAU;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::{OrnatenessTier, WearTier};

use super::super::super::common::quat_x;
use super::super::super::craftwork::machine_loads::{
    STRAP, Skin, band, cushion, dial, fishing_rod, glazed, skinned, wire,
};
use super::super::super::craftwork::{UPRIGHT as LEVEL, Work, fp4, ropework, stock};
use super::super::RunaboutColours;
use super::super::profile::{FinlessForm, HullProfile};
use super::hull::{UPRIGHT, deck_run, line, panel, run_z, skin, steering_wheel, sweep, underbody};
use super::stowage::{Berths, stow};
use super::{FALLING, Fit, Launch, LaunchForm, Pens, trim};

/// The demihull's plan form: slim, full aft, a knife bow.
const PLAN: &[(f32, f32)] = &[
    (-0.500, 0.90),
    (-0.300, 1.00),
    (-0.050, 1.00),
    (0.150, 0.92),
    (0.290, 0.74),
    (0.390, 0.52),
    (0.460, 0.28),
    (0.500, 0.06),
];

/// The demihull's half-beam over the blueprint's (the form's `beam`), and
/// the whole craft's beam over the blueprint's: the two hulls sit at
/// +-(overall / 2 - demihull half-beam).
const DEMIHULL_BEAM: f32 = 0.52;
const OVERALL_BEAM: f32 = 1.62;

/// How far forward the bridge deck runs, as a fraction of the length; the
/// bows stand clear of it.
const BRIDGE_FWD: f32 = 0.22;

/// The bridge deck's crown, as a section-depth factor on its own sweep.
const BRIDGE_CROWN: f32 = 0.10;

pub(super) struct Catamaran;

const FORM: LaunchForm = LaunchForm {
    plan: PLAN,
    planing: FinlessForm {
        beam: DEMIHULL_BEAM,
        freeboard: 0.64,
        bow_rise: 1.45,
        stern_rise: 0.0,
        section: 1.45,
        allowance: 0.030,
        sheer: FALLING,
    },
    screen: 0.060,
    cockpit_aft: -0.300,
};

/// Each demihull's centreline offset from the craft's, read off the demihull
/// profile alone (its half-beam carries the blueprint's beam).
pub(super) fn demihull_offset(hull: &HullProfile) -> f32 {
    hull.half_beam * (OVERALL_BEAM / DEMIHULL_BEAM) - hull.half_beam
}

/// The bridge deck's top at `z`, `x` off the centreline.
fn deck_top(hull: &HullProfile, off: f32, z: f32, x: f32) -> f32 {
    let r = off + hull.half_beam_at(z);
    hull.sheer_z(z) + r * BRIDGE_CROWN * (1.0 - (x / r).powi(2)).max(0.0).sqrt()
}

impl Launch for Catamaran {
    fn form(&self) -> &'static LaunchForm {
        &FORM
    }

    fn overall_beam(&self, hull: &HullProfile) -> f32 {
        2.0 * (demihull_offset(hull) + hull.half_beam)
    }

    /// The crossbeam from hull to hull under the bridge deck: the waterline
    /// centre, where the travel pose puts the root, is open tunnel here.
    fn root(&self, hull: &HullProfile, c: &RunaboutColours) -> Generator {
        let l = hull.loa;
        let z = -0.10 * l;
        let y = hull.sheer_z(z) - l * 0.010;
        let off = demihull_offset(hull);
        line(
            &[([-off, y, z], l * 0.012), ([off, y, z], l * 0.012)],
            8,
            &c.leg,
        )
    }

    fn build(&self, kids: &mut Vec<Generator>, w: &mut Pens, f: &Fit) {
        let (hull, c, ctx) = (f.hull, f.c, f.ctx);
        let l = hull.loa;
        let off = demihull_offset(hull);
        let hulls = [-off, off];
        for x0 in hulls {
            skin(kids, hull, c, x0, 0.0);
            underbody(kids, hull, &c.antifoul, &c.bronze, x0, false);
        }
        // The bridge deck: an UPPER half-pipe over the demihulls' own
        // stations, its radius reaching each one's outer rail.
        let z1 = BRIDGE_FWD * l;
        let bridge: Vec<_> = run_z(hull, hull.transom_z(), z1)
            .into_iter()
            .map(|z| {
                (
                    [0.0, hull.sheer_z(z) - l * 0.002, z],
                    off + hull.half_beam_at(z) * 0.985,
                )
            })
            .collect();
        kids.push(sweep(
            &bridge,
            16,
            [1.0, BRIDGE_CROWN, 1.0],
            [0.0, 0.5],
            &c.deck,
            0.0,
        ));
        // Each bow's own foredeck, forward of the bridge.
        for x0 in hulls {
            kids.push(deck_run(
                hull,
                z1 - l * 0.04,
                hull.stem_z() - l * 0.004,
                &c.deck,
                x0,
            ));
        }
        // The centre console.
        let cz = -0.02 * l;
        let (cw, ch, cd) = (l * 0.17, l * 0.12, l * 0.11);
        let cy = deck_top(hull, off, cz, 0.0);
        kids.push(panel(
            [cw, ch, cd],
            &c.console,
            [0.0, cy + ch * 0.5 - l * 0.006, cz],
            UPRIGHT,
            l * 0.02,
        ));
        // Its screen: a small frame over the console's forward edge.
        let sy = cy + ch - l * 0.006;
        let r = l * 0.005;
        let hw = cw * 0.52;
        kids.push(line(
            &[
                ([-hw, sy - l * 0.004, cz + cd * 0.20], r),
                ([-hw, sy + l * 0.05, cz + cd * 0.05], r),
                ([0.0, sy + l * 0.056, cz + cd * 0.30], r),
                ([hw, sy + l * 0.05, cz + cd * 0.05], r),
                ([hw, sy - l * 0.004, cz + cd * 0.20], r),
            ],
            8,
            &c.chrome,
        ));
        steering_wheel(
            kids,
            hull,
            c,
            [0.0, cy + ch * 0.80, cz - cd * 0.52],
            l * 0.024,
        );
        // A helm seat on a pedestal behind it.
        let hz = cz - cd * 0.5 - l * 0.10;
        let hy = deck_top(hull, off, hz, 0.0);
        kids.push(line(
            &[
                ([0.0, hy - l * 0.004, hz], l * 0.014),
                ([0.0, hy + l * 0.06, hz], l * 0.012),
            ],
            6,
            &c.chrome,
        ));
        kids.push(panel(
            [l * 0.10, l * 0.030, l * 0.075],
            &c.upholstery,
            [0.0, hy + l * 0.07, hz],
            UPRIGHT,
            l * 0.012,
        ));
        kids.push(panel(
            [l * 0.10, l * 0.060, l * 0.020],
            &c.upholstery,
            [0.0, hy + l * 0.105, hz - l * 0.035],
            quat_x(-0.25),
            l * 0.008,
        ));
        // Twin outboards, one on each transom. Worn: one engine was replaced,
        // and its white cowl does not match - on a catamaran the engines are
        // what the chase camera sees, where a deck patch on a pale deck was
        // invisible.
        let t = hull.transom_z();
        let worn = matches!(ctx.wear, WearTier::Worn | WearTier::Battered);
        for (i, x0) in hulls.into_iter().enumerate() {
            let y = hull.sheer_z(t);
            let (cwid, chgt, cdep) = (l * 0.070, l * 0.105, l * 0.090);
            let cowl = if worn && i == 0 { &c.cowl_odd } else { &c.cowl };
            kids.push(panel(
                [cwid, chgt, cdep],
                cowl,
                [x0, y + chgt * 0.40, t - cdep * 0.50],
                UPRIGHT,
                l * 0.028,
            ));
            let leg = [
                ([x0, y + l * 0.004, t - cdep * 0.40], l * 0.020),
                (
                    [x0, hull.keel_at(t) - l * 0.035, t - cdep * 0.45],
                    l * 0.016,
                ),
            ];
            kids.push(sweep(&leg, 8, [0.45, 1.0, 1.0], [0.0, 1.0], &c.leg, 0.0));
        }
        if ctx.ornateness != OrnatenessTier::Plain {
            // A T-top: canvas on a chrome frame over the console and helm.
            let h = l * 0.30;
            let (z_a, z_b) = (cz + cd * 0.1, hz - l * 0.02);
            for z in [z_a, z_b] {
                let y = deck_top(hull, off, z, cw * 0.45);
                kids.push(line(
                    &[
                        ([-cw * 0.45, y - l * 0.004, z], l * 0.006),
                        ([-cw * 0.45, cy + h * 0.98, z], l * 0.006),
                        // Held down by a third point, or the bend swings out
                        // over the canvas.
                        ([-cw * 0.36, cy + h, z], l * 0.006),
                        ([0.0, cy + h, z], l * 0.006),
                        ([cw * 0.36, cy + h, z], l * 0.006),
                        ([cw * 0.45, cy + h * 0.98, z], l * 0.006),
                        ([cw * 0.45, y - l * 0.004, z], l * 0.006),
                    ],
                    6,
                    &c.chrome,
                ));
            }
            let top = [
                ([0.0, cy + h - l * 0.002, z_b - l * 0.04], cw * 0.62),
                ([0.0, cy + h - l * 0.002, z_a + l * 0.04], cw * 0.62),
            ];
            kids.push(sweep(
                &top,
                10,
                [1.0, 0.14, 1.0],
                [0.0, 0.5],
                &c.canvas,
                0.0,
            ));
        }
        if ctx.ornateness == OrnatenessTier::Ornate {
            // A wakeboard tower over the helm - SportsRec's own silhouette.
            let z = hz - l * 0.02;
            let x = off;
            let y = deck_top(hull, off, z, x);
            let top = cy + l * 0.36;
            let t = l * 0.010;
            kids.push(line(
                &[
                    ([-x, y - l * 0.004, z + l * 0.02], t),
                    ([-x * 0.85, top - l * 0.04, z - l * 0.03], t),
                    ([-x * 0.45, top, z - l * 0.05], t),
                    ([x * 0.45, top, z - l * 0.05], t),
                    ([x * 0.85, top - l * 0.04, z - l * 0.03], t),
                    ([x, y - l * 0.004, z + l * 0.02], t),
                ],
                8,
                &c.chrome,
            ));
        }
        if ctx.wear == WearTier::Battered {
            // A tarp lashed over the console, and a fuel can aft.
            let tarp = [
                ([0.0, cy + ch - l * 0.012, cz - cd * 0.55], cw * 0.56),
                ([0.0, cy + ch - l * 0.008, cz + cd * 0.55], cw * 0.56),
            ];
            kids.push(sweep(&tarp, 10, [1.0, 0.45, 1.0], [0.0, 0.5], &c.tarp, 0.0));
            let can = l * 0.050;
            let z = t + l * 0.10;
            kids.push(panel(
                [can * 0.95, can * 1.2, can * 0.55],
                &c.can,
                [0.0, deck_top(hull, off, z, 0.0) + can * 0.6 - l * 0.004, z],
                UPRIGHT,
                l * 0.004,
            ));
        }
        let sizes = Sizes {
            cz,
            cy,
            console: [cw, ch, cd],
            hz,
            hy,
        };
        trampoline(&mut w.trim, f);
        deck_trim(&mut w.trim, f);
        console_trim(&mut w.cabin, f, &sizes);
        outboard_trim(&mut w.trim, f);
        cushions(&mut w.cabin, f);
        if ctx.ornateness != OrnatenessTier::Plain {
            rods(&mut w.goods, f, &sizes);
        }
        let at = |x: f32, z: f32| Vec3::new(x, deck_top(hull, off, z * l, x), z * l);
        let long = 0.60 * off;
        stow(
            &mut w.goods,
            f,
            &Berths {
                pad: [at(-0.32 * off, -0.330), at(0.10 * off, -0.300)],
                seats: [at(-0.62 * off, -0.205), at(-0.50 * off, 0.020)],
                mate: at(0.42 * off, 0.110),
                long: [at(long, -0.43), at(long, -0.10)],
            },
        );
    }
}

/// Where the console and the helm seat of a catamaran stand.
struct Sizes {
    /// The console's middle along her, its foot, and its `[wide, high, deep]`.
    cz: f32,
    cy: f32,
    console: [f32; 3],
    /// The seat's place along her, and the deck there.
    hz: f32,
    hy: f32,
}

/// The net between her bows: a beam from stem to stem, and a rope mesh laced
/// to it, to the hulls and to the bridge deck.
fn trampoline(w: &mut Work, f: &Fit) {
    let (hull, k) = (f.hull, f.k);
    let l = hull.loa;
    let off = demihull_offset(hull);
    let [z0, z1] = [BRIDGE_FWD * l - 0.004 * l, 0.392 * l];
    let y = |z: f32| hull.sheer_z(z) + 0.004 * l;
    let half = |z: f32| off - hull.half_beam_at(z) * 0.72;
    let beam = Vec3::new(off, y(z1), z1);
    w.rod(
        f.p.bright,
        [-beam.x, beam.y, beam.z],
        beam.to_array(),
        0.018 * k,
        0.0,
    );
    for i in 0..9 {
        let x = i as f32 / 4.0 - 1.0;
        let edge = (i == 0) || (i == 8);
        wire(
            w,
            stock::HEMP,
            &[
                Vec3::new(x * half(z0), y(z0), z0),
                Vec3::new(x * half(z1), y(z1), z1),
            ],
            if edge { 0.0085 * k } else { 0.0045 * k },
        );
    }
    for i in 0..7 {
        let z = z0 + (z1 - z0) * i as f32 / 6.0;
        let a = Vec3::new(half(z) + 0.03 * k, y(z) - 0.001, z);
        wire(
            w,
            stock::HEMP,
            &[Vec3::new(-a.x, a.y, a.z), a],
            if i % 6 == 0 { 0.0085 * k } else { 0.0045 * k },
        );
    }
}

/// Her deck: stripes on her bows, a non-skid mat with a seam round it, a
/// hatch on either hull, cleats, a rail round each bow - and the prints of
/// the cat she is called after, all the way up the port side.
fn deck_trim(w: &mut Work, f: &Fit) {
    let (hull, p, k) = (f.hull, f.p, f.k);
    let l = hull.loa;
    let off = demihull_offset(hull);
    let top = |x: f32, z: f32| Vec3::new(x, deck_top(hull, off, z, x), z);
    let over = |x: f32, z: f32| {
        let e = 0.004;
        let dx = top(x + e, z) - top(x - e, z);
        let dz = top(x, z + e) - top(x, z - e);
        (top(x, z), dz.cross(dx).normalize_or(Vec3::Y))
    };
    let accent = p.accent.clear_of(p.deck, p.accent.shade(0.45));
    for side in [-1.0f32, 1.0] {
        // Two stripes down each bow, off her own little foredeck.
        for (x, wide) in [(-0.18f32, 0.040f32), (0.34, 0.016)] {
            let run: Vec<(Vec3, Vec3)> = (0..=4)
                .map(|i| {
                    let z = (0.235 + 0.050 * i as f32) * l;
                    let hb = hull.half_beam_at(z);
                    let (at, out) = trim::on_deck(hull, z, x * hb);
                    (at + Vec3::X * side * off, out)
                })
                .collect();
            band(w, accent, &run, [wide * k, 0.016]);
        }
        // And a tabby's, in from either side of her after deck.
        for (i, zf) in [-0.452f32, -0.390, -0.328].into_iter().enumerate() {
            let long = 0.32 + 0.06 * (i % 2) as f32;
            // Broad at the rail, and running out in a point that hooks ahead.
            let stripe = skinned(
                |u, v| {
                    let wide = 0.090 * k * (1.0 - 0.92 * v.powf(1.4));
                    let z = (zf + 0.045 * v * v) * l + (u - 0.5) * wide;
                    let r = off + hull.half_beam_at(z);
                    top(side * r * (0.965 - long * v), z)
                },
                Vec3::new(0.0, hull.sheer_z(0.0) - l, zf * l),
            );
            glazed(w, accent, &stripe, [1, 4], 0.003 * k);
            // Pegged to the deck, which is drawn flatter than it is told.
            for v in [0.25f32, 0.75] {
                let (at, out) = stripe.at(0.5, v);
                let [head, foot] = [0.003, -0.030].map(|by| (at + out * by * k).to_array());
                w.bar(accent, head, foot, 0.010 * k);
            }
        }
        // The seam of the mat she is walked on, ahead of them.
        let edge = |z: f32| (off + hull.half_beam_at(z)) * 0.80;
        let run: Vec<(Vec3, Vec3)> = (0..=6)
            .map(|i| {
                let z = (-0.268 + 0.076 * i as f32) * l;
                over(side * edge(z), z)
            })
            .collect();
        band(w, accent, &run, [0.012 * k, 0.014]);
        // A hatch in the hull's back, round-cornered by its two drums.
        let (at, out) = over(side * off, 0.115 * l);
        let up = Quat::from_rotation_arc(Vec3::Y, out);
        w.drum(
            p.bright,
            [0.062 * k, 0.012 * k],
            at.to_array(),
            fp4(up),
            0.0,
        )
        .drum(
            trim::SMOKED,
            [0.052 * k, 0.018 * k],
            at.to_array(),
            fp4(up),
            0.0,
        )
        .block_turned(
            p.bright,
            [0.040 * k, 0.018 * k, 0.018 * k],
            (at - Vec3::Z * 0.060 * k).to_array(),
            fp4(up),
        );
        for z in [-0.455f32, 0.300] {
            let at = if z < 0.0 {
                over(side * off * 1.10, z * l)
            } else {
                let (at, out) = trim::on_deck(hull, z * l, 0.0);
                (at + Vec3::X * side * off, out)
            };
            w.put(
                &ropework::cleat(0.95 * k),
                at.0 - at.1 * 0.006 * k,
                Quat::from_rotation_arc(Vec3::Y, at.1),
            );
        }
        // The rail: down the outside of the bow and round its point.
        let foot = |z: f32| {
            let hb = hull.half_beam_at(z * l);
            Vec3::new(
                side * (off + 0.84 * hb),
                hull.sheer_z(z * l) + 0.004 * l,
                z * l,
            )
        };
        let high = Vec3::Y * 0.085 * k;
        let rail = [
            foot(0.215),
            foot(0.245) + high,
            foot(0.330) + high,
            foot(0.410) + high,
            foot(0.462) + high * 0.75,
            foot(0.478),
        ];
        wire(w, p.bright, &rail, 0.0085 * k);
        for z in [0.330f32, 0.410] {
            wire(w, p.bright, &[foot(z), foot(z) + high], 0.007 * k);
        }
    }
    // Paws: a pad and four toes, left and right by turns.
    for i in 0..7 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let z = (-0.440 + 0.090 * i as f32) * l;
        let (at, out) = over(-0.60 * off + side * 0.042 * k, z);
        let turn = Quat::from_rotation_arc(Vec3::Y, out);
        let mut paw = Work::new();
        paw.stump(
            accent,
            [0.050, 0.022, 0.038],
            [0.0, -0.007, 0.0],
            LEVEL,
            0.12,
        );
        for (x, z) in [
            (-0.030f32, 0.024f32),
            (-0.011, 0.038),
            (0.011, 0.038),
            (0.030, 0.024),
        ] {
            paw.stump(accent, [0.017, 0.022, 0.023], [x, -0.007, z], LEVEL, 0.2);
        }
        w.put(&paw.scaled(k), at, turn);
    }
}

/// The console: a dash with dials and throttles on its after face, a screen
/// of glass, a compass, a rail to hold on by, and a seat on its front; the
/// helm seat's pleats.
fn console_trim(w: &mut Work, f: &Fit, s: &Sizes) {
    let (p, k) = (f.p, f.k);
    let l = f.hull.loa;
    let v = Vec3::new;
    let [cw, ch, cd] = s.console;
    let (aft, fore, top) = (s.cz - cd / 2.0, s.cz + cd / 2.0, s.cy + ch - 0.006 * l);
    // The dash.
    w.block(
        stock::SHADE,
        [cw * 0.74, ch * 0.40, 0.012 * k],
        [0.0, s.cy + ch * 0.70, aft - 0.001],
    );
    for (x, r, turn) in [(-0.27f32, 0.026f32, 0.7f32), (0.27, 0.026, -0.6)] {
        w.put(
            &dial(p.bright, r * k, turn),
            v(x * cw, s.cy + ch * 0.72, aft - 0.010 * k),
            Quat::from_rotation_y(std::f32::consts::PI),
        );
    }
    let wheel = v(0.0, s.cy + ch * 0.80, s.cz - cd * 0.52);
    trim::spokes(w, p.bright, wheel.to_array(), l * 0.024);
    // Two throttles, one a little ahead of the other.
    for (x, lean) in [(0.375f32, 0.35f32), (0.42, 0.10)] {
        let foot = v(x * cw, top - 0.004, aft + 0.030 * k);
        let head = foot + v(0.0, lean.cos(), lean.sin()) * 0.060 * k;
        w.bar(p.bright, foot.to_array(), head.to_array(), 0.008 * k)
            .block(
                f.p.accent,
                [0.014 * k, 0.018 * k, 0.018 * k],
                head.to_array(),
            );
    }
    // A compass on top, and the grab rail either side.
    w.drum(
        p.bright,
        [0.030 * k, 0.020 * k],
        [0.0, top + 0.006 * k, s.cz],
        trim::yawed(0.0),
        0.2,
    )
    .drum(
        trim::SMOKED,
        [0.024 * k, 0.020 * k],
        [0.0, top + 0.022 * k, s.cz],
        trim::yawed(0.0),
        0.5,
    );
    for side in [-1.0f32, 1.0] {
        let x = side * (cw / 2.0 + 0.016 * k);
        wire(
            w,
            p.bright,
            &[
                v(side * cw * 0.48, s.cy + ch * 0.30, s.cz),
                v(x, s.cy + ch * 0.36, s.cz),
                v(x, s.cy + ch * 0.78, s.cz),
                v(side * cw * 0.48, s.cy + ch * 0.84, s.cz),
            ],
            0.008 * k,
        );
    }
    // The screen, smoked, inside its frame.
    let sy = s.cy + ch - 0.006 * l;
    let hw = cw * 0.50;
    let on = |x: f32, t: f32| {
        let bow = 1.0 - x.abs();
        let z = s.cz + cd * (0.20 - 0.15 * t + 0.25 * t * bow);
        v(
            x * hw,
            sy - 0.004 * l * (1.0 - t) + (0.050 + 0.006 * bow) * l * t,
            z,
        )
    };
    trim::visor(w, &on);
    // The seat on her front: a cooler with a cushion for a lid.
    let front = [cw * 0.80, ch * 0.42, 0.066 * l];
    let deck = s.cy - 0.012 * l;
    let zf = fore + front[2] / 2.0 - 0.004;
    w.block(
        stock::LIME,
        [front[0], ch * 0.42, front[2]],
        [0.0, deck + ch * 0.21, zf],
    )
    .block(
        stock::SHADE,
        [front[0] * 0.24, 0.018 * k, 0.010],
        [0.0, deck + ch * 0.33, zf + front[2] / 2.0],
    );
    w.put(
        &cushion(
            [p.hide, p.cream],
            [front[0] * 1.02, 0.044 * k, front[2] * 1.04],
        ),
        v(0.0, deck + ch * 0.41, zf),
        Quat::IDENTITY,
    );
    // The helm seat's rolls, on its cushion and its back.
    let seat = v(0.0, s.hy + 0.085 * l, s.hz);
    let step = 0.10 * l * 0.86 / 4.0;
    let lean = Quat::from_rotation_x(-0.25);
    let back = v(0.0, s.hy + 0.105 * l, s.hz - 0.035 * l);
    for i in 0..4 {
        let x = step * (i as f32 - 1.5);
        let coat = if i % 3 == 0 { p.hide } else { p.cream };
        w.rod(
            coat,
            [x, seat.y - step * 0.28, seat.z - 0.022 * l],
            [x, seat.y - step * 0.28, seat.z + 0.036 * l],
            step * 0.50,
            0.0,
        )
        .rod(
            coat,
            (back + lean * v(x, -0.012 * l, 0.010 * l - step * 0.28)).to_array(),
            (back + lean * v(x, 0.028 * l, 0.010 * l - step * 0.28)).to_array(),
            step * 0.50,
            0.0,
        );
    }
}

/// What makes a cowl an outboard: a stripe over it, a vent, a clamp on the
/// transom, a plate over the water and a screw under it; and the bar that
/// turns the pair as one.
fn outboard_trim(w: &mut Work, f: &Fit) {
    let (hull, p, k) = (f.hull, f.p, f.k);
    let l = hull.loa;
    let off = demihull_offset(hull);
    let t = hull.transom_z();
    let y = hull.sheer_z(t);
    let [wide, high, deep] = [0.070 * l, 0.105 * l, 0.090 * l];
    let z = t - deep * 0.50;
    let (top, foot) = (y + high * 0.90, y - high * 0.10);
    for side in [-1.0f32, 1.0] {
        let x = side * off;
        w.block(p.accent, [wide * 0.30, 0.007, deep * 0.90], [x, top, z])
            .block(
                p.accent,
                [wide * 0.30, high * 0.70, 0.007],
                [x, top - high * 0.35, z - deep * 0.5],
            )
            .block(stock::LIME, [wide * 0.10, 0.009, deep * 0.90], [x, top, z])
            .block(
                stock::LIME,
                [wide * 0.10, high * 0.70, 0.009],
                [x, top - high * 0.35, z - deep * 0.5],
            );
        for e in [-1.0f32, 1.0] {
            for i in 0..3 {
                w.block(
                    stock::IRON,
                    [0.007, 0.007 * k, deep * 0.34],
                    [x + e * wide * 0.5, top - (0.18 + 0.10 * i as f32) * high, z],
                );
            }
        }
        // The clamp, and the leg's plate and screw.
        w.block(
            stock::IRON,
            [wide * 0.62, high * 0.46, 0.060 * k],
            [x, foot + 0.002, t - 0.012 * k],
        );
        let deepest = hull.keel_at(t) - 0.035 * l;
        let leg = t - deep * 0.45;
        w.block(
            stock::IRON,
            [0.075 * k, 0.010 * k, 0.130 * k],
            [x, deepest + 0.045 * l, leg - 0.020 * k],
        )
        .rod(
            stock::IRON,
            [x, deepest + 0.012 * l, leg + 0.060 * k],
            [x, deepest + 0.012 * l, leg - 0.060 * k],
            0.022 * k,
            0.45,
        );
        // What holds the two to the leg: each of its ends lies in one of them.
        w.bar(
            stock::IRON,
            [x, deepest + 0.045 * l, leg],
            [x, deepest + 0.012 * l, leg],
            0.012 * k,
        );
        let hub = Vec3::new(x, deepest + 0.012 * l, leg - 0.064 * k);
        let mut screw = Work::new();
        screw.coin(stock::BRASS, [0.016 * k, 0.034 * k], [0.0; 3]);
        for i in 0..3 {
            let a = TAU * i as f32 / 3.0;
            let out = Vec3::new(a.cos(), a.sin(), 0.0);
            screw.strip(
                stock::BRASS,
                [out * 0.010 * k, out * 0.058 * k],
                [0.040 * k, 0.006],
                Vec3::Z + Vec3::Z.cross(out) * 0.55,
            );
        }
        w.put(&screw, hub, Quat::IDENTITY);
    }
    let bar = Vec3::new(off, y + high * 0.10, t - 0.004);
    wire(
        w,
        p.bright,
        &[Vec3::new(-bar.x, bar.y, bar.z), bar],
        0.009 * k,
    );
}

/// Two cushions on each hull's back, abaft the helm, in turn of the two
/// hides; a strap over each pair.
fn cushions(w: &mut Work, f: &Fit) {
    let (hull, p, k) = (f.hull, f.p, f.k);
    let l = hull.loa;
    let off = demihull_offset(hull);
    let x = 0.86 * off;
    for (i, z) in [-0.330f32, -0.262].into_iter().enumerate() {
        let z = z * l;
        let y = deck_top(hull, off, z, x) - 0.012 * k;
        let hides = if i == 0 {
            [p.hide, p.cream]
        } else {
            [p.cream, p.hide]
        };
        w.put(
            &cushion(hides, [0.190 * k, 0.050 * k, 0.180 * k]),
            Vec3::new(-x, y, z),
            Quat::from_rotation_z(0.10),
        );
    }
}

/// Three rods in holders on the after edge of her top, and a net to land
/// what they catch.
fn rods(w: &mut Work, f: &Fit, s: &Sizes) {
    let (p, k) = (f.p, f.k);
    let l = f.hull.loa;
    let cw = s.console[0];
    let z = s.hz - 0.02 * l;
    let y = s.cy + 0.30 * l;
    for (i, x) in [-0.34f32, 0.0, 0.34].into_iter().enumerate() {
        let foot = Vec3::new(x * cw, y - 0.030 * k, z - 0.012 * k);
        let lean = Quat::from_rotation_x(-0.74 - 0.05 * i as f32)
            * Quat::from_rotation_z((1.0 - i as f32) * 0.14);
        let up = lean * Vec3::Y;
        w.rod(
            p.bright,
            (foot - up * 0.012 * k).to_array(),
            (foot + up * 0.085 * k).to_array(),
            0.015 * k,
            0.0,
        );
        let long = 0.44 - 0.03 * i as f32;
        w.put(
            &fishing_rod(STRAP.shade(1.6), stock::IRON, long).scaled(k),
            foot + up * 0.004 * k,
            lean,
        );
    }
}
