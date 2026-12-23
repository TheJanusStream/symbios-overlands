//! The coastal launch: a varnished gentleman's runabout (#1372) - the
//! CoastalResort and CivicCampus runabout. Her hull is mahogany under gloss
//! varnish whatever the scheme (the BRIGHTWORK finish, not the Plank texture,
//! #784), her decks are planked, and the scheme's colour is on her benches.

use bevy::math::{Quat, Vec3};

use crate::pds::generator::{Generator, UvMapping};
use crate::seeded_defaults::{OrnatenessTier, WearTier};

use super::super::super::craftwork::machine_loads::{self as goods, LEAF, RED, band, pane};
use super::super::super::craftwork::{Coat, Grain, along, device, stock, thrown};
use super::super::profile::FinlessForm;
use super::dressing::{Hatch, flagstaff, surrey_top, wear_ladder};
use super::hull::{
    DECK_CROWN, HULL_HOLLOW, UPRIGHT, bench, cockpit_sole, deck_run, panel, skin, steering_wheel,
    stem_band, topsides_at, underbody, windscreen,
};
use super::stowage::{Berths, stow};
use super::trim;
use super::{FALLING, Fit, Launch, LaunchForm, Pens};

/// The compound between her deck's planks, and the stain of the planks that
/// frame them.
const CAULK: Coat = Coat::new([0.80, 0.70, 0.52], 0.70);

/// The launch's plan form, `(z fraction of LOA, half-beam fraction)` transom
/// to stem: the half-beam held FULL to a wide flat transom and a fine raked
/// entry. The keel is `sheer - half_beam x section`, so where the beam falls
/// away the forefoot cuts up by itself and the stem leans forward over it.
const PLAN: &[(f32, f32)] = &[
    (-0.500, 0.94),
    (-0.380, 0.98),
    (-0.200, 1.00),
    (-0.020, 1.00),
    (0.120, 0.95),
    (0.240, 0.84),
    (0.340, 0.67),
    (0.420, 0.46),
    (0.470, 0.27),
    (0.500, 0.06),
];

pub(super) struct Coastal;

const FORM: LaunchForm = LaunchForm {
    plan: PLAN,
    planing: FinlessForm {
        beam: 1.22,
        freeboard: 0.70,
        bow_rise: 1.05,
        stern_rise: 0.0,
        section: 0.64,
        allowance: 0.040,
        sheer: FALLING,
    },
    screen: 0.080,
    cockpit_aft: -0.250,
};

impl Launch for Coastal {
    fn form(&self) -> &'static LaunchForm {
        &FORM
    }

    fn build(&self, kids: &mut Vec<Generator>, w: &mut Pens, f: &Fit) {
        let (hull, c, p, k) = (f.hull, f.c, f.p, f.k);
        let l = hull.loa;
        let v = Vec3::new;
        let cockpit = FORM.cockpit(hull);
        let (za, zf) = cockpit;
        skin(kids, hull, c, 0.0, HULL_HOLLOW);
        underbody(kids, hull, &c.antifoul, &c.bronze, 0.0, true);
        // The planked foredeck from the dash to the stem and the after deck
        // from the cockpit to the transom - the cockpit is the gap.
        let bow = hull.stem_z() - l * 0.004;
        let boards = Grain::Wood.over(c.deck.clone(), 7.0, 90.0);
        for (z0, z1) in [(zf, bow), (hull.transom_z(), za)] {
            let deck = deck_run(hull, z0, z1, &boards, 0.0);
            kids.push(thrown(deck, UvMapping::PlanarY));
        }
        planking(w, f, cockpit);
        let sole_y = cockpit_sole(kids, hull, c, cockpit);
        // The driver's bench just abaft the dash, the rear bench against the
        // after deck.
        let front = bench(
            kids,
            hull,
            c,
            zf - l * 0.085,
            l * 0.065,
            sole_y,
            l * 0.050,
            l * 0.070,
            0.30,
        );
        let rear = bench(
            kids,
            hull,
            c,
            za + l * 0.050,
            l * 0.060,
            sole_y,
            l * 0.050,
            l * 0.060,
            0.30,
        );
        for seat in [&front, &rear] {
            seat.pleat(&mut w.cabin, [p.hide, p.cream], p.bright, 9);
        }
        let screen = [zf + l * 0.005, l * 0.070, l * 0.030, 0.93];
        windscreen(
            kids, hull, c, screen[0], screen[1], screen[2], screen[3], true,
        );
        trim::streaks(&mut w.trim, &trim::screen_at(hull, screen));
        let wheel = [
            -hull.half_beam * 0.38,
            hull.sheer_z(zf) + l * 0.018,
            zf - l * 0.022,
        ];
        steering_wheel(kids, hull, c, wheel, l * 0.028);
        trim::spokes(&mut w.trim, p.bright, wheel, l * 0.028);
        // The dash and the wall under the after deck, in the hull's wood.
        for z in [zf + 0.004 * k, za - 0.004 * k] {
            trim::bulkhead(&mut w.cabin, p.wood.shade(1.25), hull, z);
        }
        trim::dials(
            &mut w.trim,
            f,
            zf,
            &[
                ([-0.16, 0.05], 0.030, 0.6),
                ([0.0, 0.10], 0.036, -0.8),
                ([0.16, 0.05], 0.030, 1.4),
                ([0.50, -0.12], 0.022, 0.1),
            ],
        );
        trim::sole_seams(&mut w.cabin, f, cockpit, sole_y);
        trim::coaming(&mut w.cabin, p.hide, f, cockpit, 0.016 * k, true);
        // The engine hatch: a raised varnished box on the after deck.
        let hz = (hull.transom_z() + za) * 0.5 + l * 0.02;
        let hatch_len = (za - hull.transom_z()) * 0.60;
        let hy = hull.sheer_z(hz) + hull.half_beam_at(hz) * DECK_CROWN * 0.6;
        let hw = hull.half_beam_at(hz) * 1.10;
        kids.push(panel(
            [hw, l * 0.030, hatch_len],
            &c.hatch,
            [0.0, hy + l * 0.008, hz],
            UPRIGHT,
            l * 0.02,
        ));
        stem_band(kids, hull, c);
        cutwater(w, f);
        fittings(w, f, cockpit);
        let mut top = hy + l * 0.023;
        if f.ctx.ornateness == OrnatenessTier::Plain {
            // Two leaves, hinged at the sides, with a grating in each.
            w.trim.block(
                stock::SHADE,
                [0.008 * k, 0.006, hatch_len * 0.96],
                [0.0, top, hz],
            );
            for side in [-1.0f32, 1.0] {
                for i in 0..5 {
                    w.trim.block(
                        stock::SHADE,
                        [hw * 0.24, 0.006, 0.011 * k],
                        [side * hw * 0.25, top, hz + (i as f32 - 2.0) * 0.026 * k],
                    );
                }
                for e in [-0.30f32, 0.30] {
                    w.trim.block(
                        p.bright,
                        [0.030 * k, 0.008, 0.018 * k],
                        [side * hw * 0.44, top, hz + e * hatch_len],
                    );
                }
            }
        } else {
            // A sunpad on the engine hatch, in the scheme's own leather.
            let pad = [hull.half_beam_at(hz) * 1.00, l * 0.022, hatch_len * 0.86];
            kids.push(panel(
                pad,
                &c.upholstery,
                [0.0, hy + l * 0.030, hz],
                UPRIGHT,
                l * 0.03,
            ));
            top = hy + l * 0.041;
            quilt(w, f, [pad[0], pad[2]], top, hz);
            flagstaff(kids, hull, c);
        }
        if f.ctx.ornateness == OrnatenessTier::Ornate {
            surrey_top(kids, w, f, cockpit);
        }
        let hatch = Hatch {
            z: hz,
            len: hatch_len,
            top: hy + l * 0.023,
        };
        let tarped = wear_ladder(kids, w, f, cockpit, &hatch);
        // A tarp falls away to both sides of its middle.
        let low = |by: f32| if tarped > top { tarped - by * k } else { top };
        let (pad, bed) = (low(0.022), low(0.008));
        let hb = hull.half_beam_at(za);
        let seat = |b: &trim::Bench, x: f32| b.seat + v(x * hb, 0.004 * k, 0.012 * k);
        let long = 0.14 * hb;
        stow(
            &mut w.goods,
            f,
            &Berths {
                pad: [v(-0.30 * hb, pad, hz), v(0.24 * hb, pad, hz)],
                seats: [seat(&rear, -0.46), seat(&rear, 0.46)],
                mate: seat(&front, 0.40),
                long: [v(long, bed, hz - hatch_len * 0.35), rear.crest(long)],
            },
        );
    }
}

/// Her deck as it is laid: a king plank down the middle, a covering board
/// round the edge, both in a dark stain, and pale seams between the planks.
fn planking(w: &mut Pens, f: &Fit, (za, zf): (f32, f32)) {
    let (hull, k) = (f.hull, f.k);
    let l = hull.loa;
    let stain = f.p.deck.shade(0.42);
    let seam = [0.0075 * k, 0.010];
    for (run, n, king) in [
        ([zf + l * 0.012, 0.478 * l], 7usize, true),
        ([hull.transom_z() + l * 0.006, za - l * 0.006], 3, false),
    ] {
        if king {
            trim::deck_line(&mut w.skin, stain, hull, 0.0, run, [0.052 * k, 0.012], n);
        }
        for i in 0..7 {
            for side in [-1.0f32, 1.0] {
                let x = side * (0.030 + 0.056 * i as f32) * k;
                trim::deck_line(&mut w.skin, CAULK, hull, x, run, seam, n * 2);
            }
        }
        for side in [-1.0f32, 1.0] {
            trim::margin(
                &mut w.skin,
                stain,
                hull,
                side * 0.875,
                run,
                [0.062 * k, 0.014],
                n,
            );
            trim::margin(
                &mut w.skin,
                CAULK,
                hull,
                side * 0.805,
                run,
                [0.0075 * k, 0.016],
                n,
            );
        }
    }
}

/// Chrome on her cutwater: a plate to either side of the stem band, as the
/// plates of a real one are wrapped round it.
fn cutwater(w: &mut Pens, f: &Fit) {
    let (hull, k) = (f.hull, f.k);
    let l = hull.loa;
    let on = |zf: f32, side: f32, t: f32| Vec3::from(topsides_at(hull, zf * l, side, t, 0.0));
    for side in [-1.0f32, 1.0] {
        let plate = [
            on(0.496, side, 0.04),
            on(0.440, side, 0.04),
            on(0.462, side, 0.45),
            on(0.486, side, 0.96),
            on(0.496, side, 0.96),
        ];
        let out = Vec3::new(side, 0.0, 0.9);
        pane(&mut w.trim, f.p.bright, &plate, out, 0.006 * k);
        // Two spears of chrome along the topsides.
        for (t, from, to) in [(0.55f32, 0.10f32, 0.42f32), (0.66, 0.18, 0.42)] {
            let run: Vec<(Vec3, Vec3)> = (0..=4)
                .map(|i| {
                    let z = from + (to - from) * i as f32 / 4.0;
                    (on(z, side, t), Vec3::new(side, -0.35, 0.0))
                })
                .collect();
            band(&mut w.trim, f.p.bright, &run, [0.012 * k, 0.012 * k]);
        }
    }
}

/// Chrome on her decks: cleats, a bow light with a red eye and a green one, a
/// pair of horns, two ventilators, and the figure of her owner's world let
/// into the foredeck; two pipes and a step at her transom.
fn fittings(w: &mut Pens, f: &Fit, (za, zf): (f32, f32)) {
    let (hull, p, k) = (f.hull, f.p, f.k);
    let l = hull.loa;
    let t = &mut w.trim;
    let bright = p.bright;
    trim::cleats(t, f, &[0.36 * l, -0.455 * l], 0.66);
    let (at, out) = trim::on_deck(hull, 0.425 * l, 0.0);
    let turn = Quat::from_rotation_arc(Vec3::Y, out);
    t.drum(
        bright,
        [0.026 * k, 0.030 * k],
        (at + out * 0.012 * k).to_array(),
        super::super::super::craftwork::fp4(turn),
        0.45,
    );
    for (side, coat) in [(-1.0f32, LEAF.shade(3.0)), (1.0, RED)] {
        t.rod(
            coat,
            (at + out * 0.014 * k).to_array(),
            (at + out * 0.016 * k + Vec3::new(side * 0.024, 0.0, 0.010) * k).to_array(),
            0.009 * k,
            0.0,
        );
    }
    if f.ctx.wear == WearTier::Pristine {
        // A replaced panel has no figure in it.
        let figure = device::figure(f.kit.mood, bright, 0.066 * k);
        trim::inlaid(
            t,
            hull,
            (&figure, p.deck.shade(0.42), 0.078 * k),
            0.255 * l,
            0.013 * k,
        );
    }
    for side in [-1.0f32, 1.0] {
        let (at, _) = trim::on_deck(hull, 0.135 * l, side * 0.42 * hull.half_beam_at(0.135 * l));
        t.put(&trim::ventilator(bright, 1.05 * k), at, Quat::IDENTITY);
    }
    // A horn a side of the middle, before the screen.
    let (at, _) = trim::on_deck(hull, zf + 0.046 * l, 0.075 * k);
    for (x, long) in [(0.0f32, 0.105f32), (0.036, 0.085)] {
        let a = at + Vec3::new(x, 0.014, 0.0) * k;
        t.block(
            bright,
            [0.010 * k, 0.024 * k, 0.012 * k],
            (at + Vec3::new(x, 0.004, 0.012) * k).to_array(),
        )
        .drum(
            bright,
            [0.017 * k, long * k],
            (a + Vec3::Z * long * 0.5 * k).to_array(),
            along(-Vec3::Z),
            0.68,
        )
        .drum(
            stock::SHADE,
            [0.0125 * k, 0.004],
            (a + Vec3::Z * (long + 0.001) * k).to_array(),
            along(Vec3::Z),
            0.0,
        );
    }
    // Astern.
    let tz = hull.transom_z();
    let ty = hull.sheer_z(tz);
    let hb = hull.half_beam_at(tz);
    for side in [-1.0f32, 1.0] {
        let y = ty - hb * 0.30;
        t.rod(
            bright,
            [side * hb * 0.52, y, tz + 0.02],
            [side * hb * 0.52, y - 0.004, tz - 0.030 * k],
            0.022 * k,
            0.0,
        )
        .rod(
            stock::SHADE,
            [side * hb * 0.52, y, tz],
            [side * hb * 0.52, y - 0.004, tz - 0.032 * k],
            0.016 * k,
            0.0,
        );
    }
    let step = [hb * 0.62, 0.014 * k, 0.062 * k];
    let y = ty - hb * 0.40;
    t.block(p.wood.shade(1.5), step, [0.0, y, tz - 0.018 * k]);
    for x in [-0.36f32, 0.36] {
        t.block(
            bright,
            [0.012 * k, 0.040 * k, 0.050 * k],
            [x * step[0], y - 0.020 * k, tz - 0.012 * k],
        );
    }
    // A boat hook in its clips on the after deck, beside the hatch.
    let x = -0.74 * hull.half_beam_at(-0.4 * l);
    let [a, b] =
        [tz + 0.03 * l, za - 0.02 * l].map(|z| trim::on_deck(hull, z, x).0 + Vec3::Y * 0.012 * k);
    goods::wire(t, p.wood.shade(1.9), &[a, b], 0.010 * k);
    t.block(bright, [0.030 * k, 0.014 * k, 0.030 * k], a.to_array());
    for at in [a.lerp(b, 0.12), a.lerp(b, 0.88)] {
        t.block(
            bright,
            [0.014 * k, 0.040 * k, 0.012 * k],
            (at - Vec3::Y * 0.010 * k).to_array(),
        );
    }
}

/// Seams and buttons in the sunpad: a quilt `[wide, deep]` at `top`.
fn quilt(w: &mut Pens, f: &Fit, [wide, deep]: [f32; 2], top: f32, z: f32) {
    let (p, k) = (f.p, f.k);
    for i in 0..5 {
        let x = wide * (i as f32 - 2.0) * 0.18;
        w.cabin.block(
            p.cream,
            [0.012 * k, 0.006, deep * 0.90],
            [x, top + 0.0005, z],
        );
        for j in 0..3 {
            let z = z + deep * (j as f32 - 1.0) * 0.28;
            if j != 1 && i == 0 {
                w.cabin.block(
                    p.hide.shade(0.45),
                    [wide * 0.86, 0.0065, 0.007 * k],
                    [0.0, top, z],
                );
            }
        }
    }
}
