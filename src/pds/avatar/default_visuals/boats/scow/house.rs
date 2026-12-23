//! The deckhouse aft - the one mass the chase camera sees whole, and so where
//! the scow wears her scheme - and the stovepipe up through its roof.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::math::{Quat, Vec3};

use crate::pds::avatar::default_visuals::lights;
use crate::pds::generator::Generator;

use super::super::super::common::quat_z;
use super::super::super::craftwork::{UPRIGHT, Work, boat_loads, fp4, stock};
use super::super::profile::HullProfile;
use super::super::shape::{self, line, panel, sweep, turned};
use super::hull::deck_y;
use super::{Fit, HOUSE};

/// The walls' height over the deck at their lowest foot, as a fraction of
/// the length.
const WALL_H: f32 = 0.110;

/// The walls' half-width over the deck's half-beam.
const HOUSE_HALF: f32 = 0.70;

/// The barrel roof's radius over the walls' half-width, and its rise over
/// that radius.
const ROOF_OVER: f32 = 1.14;
const ROOF_RISE: f32 = 0.30;

/// Where the deckhouse stands: every part of it, and every mount over it,
/// reads these.
pub(super) struct House {
    pub(super) za: f32,
    pub(super) zf: f32,
    pub(super) zm: f32,
    /// Its length (m).
    pub(super) ln: f32,
    /// The walls' half-width (m).
    pub(super) hw: f32,
    /// The box's floor, bedded under the deck, and the walls' top.
    pub(super) base: f32,
    pub(super) top: f32,
    /// The barrel roof's radius, and its section factor.
    pub(super) roof_r: f32,
    pub(super) roof_s: f32,
}

impl House {
    pub(super) fn new(hull: &HullProfile) -> Self {
        let l = hull.loa;
        let (za, zf) = (HOUSE.0 * l, HOUSE.1 * l);
        let zm = (za + zf) * 0.5;
        let hw = hull.half_beam_at(za).min(hull.half_beam_at(zf)) * HOUSE_HALF;
        // The deck under it rises aft with the sheer; the box's floor is
        // bedded under the deck at the house's lowest wall foot.
        let foot = [za, zm, zf]
            .into_iter()
            .map(|z| deck_y(hull, z, hw))
            .fold(f32::INFINITY, f32::min);
        Self {
            za,
            zf,
            zm,
            ln: zf - za,
            hw,
            base: foot - l * 0.008,
            top: foot + l * WALL_H,
            roof_r: hw * ROOF_OVER,
            roof_s: ROOF_RISE,
        }
    }

    /// The top of the barrel roof `x` off the centreline.
    pub(super) fn roof_y(&self, x: f32) -> f32 {
        self.top + self.roof_r * self.roof_s * (1.0 - (x / self.roof_r).powi(2)).max(0.0).sqrt()
    }

    /// Where the stovepipe stands on the roof: its foot, its height, and its
    /// radius.
    fn stovepipe(&self, hull: &HullProfile) -> ([f32; 3], f32, f32) {
        let l = hull.loa;
        let x = -self.hw * 0.42;
        let z = self.zf - self.ln * 0.28;
        ([x, self.roof_y(x) - l * 0.010, z], l * 0.150, l * 0.0115)
    }

    /// The stovepipe's open top, knocked `lean` radians askew about the
    /// length - the Steam mount, which is why [`BoatCraft::fx_mount`] takes
    /// the seed: a battered scow's steam leaves her leaning pipe.
    ///
    /// [`BoatCraft::fx_mount`]: super::super::BoatCraft::fx_mount
    pub(super) fn stovepipe_top(&self, hull: &HullProfile, lean: f32) -> [f32; 3] {
        let ([x, y, z], h, _) = self.stovepipe(hull);
        [x - lean.sin() * h, y + lean.cos() * h, z]
    }
}

/// A clapboarded box aft under an overhanging barrel roof: a lit window band
/// down each side behind its bars, with shutters and a box of flowers, a door
/// that stands ajar astern between two small windows, and the roof trim along
/// each of the roof's shoulders.
pub(super) fn deckhouse(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (hull, c, h, k) = (f.hull, f.c, f.house, f.k);
    let l = hull.loa;
    let wall_h = h.top - h.base;
    kids.push(panel(
        [h.hw * 2.0, wall_h, h.ln],
        &c.house,
        [0.0, (h.base + h.top) * 0.5, h.zm],
        shape::UPRIGHT,
        0.0,
    ));
    let over = l * 0.014;
    let eave = h.top - l * 0.002;
    kids.push(sweep(
        &[
            ([0.0, eave, h.za - over], h.roof_r),
            ([0.0, eave, h.zf + over], h.roof_r),
        ],
        12,
        [1.0, h.roof_s, 1.0],
        [0.0, 0.5],
        &c.roof,
        0.0,
    ));
    // The roof trim: a strip along each crown shoulder of the roof, bedded
    // half into it, in the seed's accent - her identity line, in frame from
    // above where a topsides line never is (#1365), and lit through `trim`
    // on a luminous style (the canal barge's neon outline). At 0.80 of the
    // roof's radius, inside its SAMPLED extent: the guard samples a tube at
    // six ring points, so its box reaches only 0.866 of the radius across and
    // a strip further out is rejected before it is tested.
    let xr = h.roof_r * 0.80;
    let yr = h.roof_y(xr);
    for side in [-1.0f32, 1.0] {
        kids.push(line(
            &[
                ([side * xr, yr, h.za - over * 0.6], l * 0.0055),
                ([side * xr, yr, h.zf + over * 0.6], l * 0.0055),
            ],
            6,
            &c.trim,
        ));
    }

    // Four clapboards a side, each leaning out over the one below it; the
    // window's own board is cut round it.
    let band_h = l * 0.034;
    let wy = h.base + wall_h * 0.62;
    let boards = 5;
    let high = (wall_h - 0.012 * k) / boards as f32;
    let row = |i: usize| h.base + 0.012 * k + high * (i as f32 + 0.5);
    let light = f.p.house.shade(1.18);
    let mut lap = |x: f32, z: f32, long: f32, y: f32, across: bool| {
        let coat = light;
        let lean = 0.10f32;
        let (size, turn) = if across {
            ([long, high * 1.04, 0.012 * k], Quat::from_rotation_x(lean))
        } else {
            (
                [0.012 * k, high * 1.04, long],
                Quat::from_rotation_z(lean * x.signum()),
            )
        };
        w.block_turned(coat, size, [x, y, z], fp4(turn));
    };
    let win_z = h.zm + h.ln * 0.04;
    let win = h.ln * 0.56;
    for i in 0..boards {
        let y = row(i);
        let cut = (y - wy).abs() < (high + band_h) * 0.5;
        for side in [-1.0f32, 1.0] {
            let x = side * (h.hw + 0.001 * k);
            if cut {
                for (a, b) in [(h.za, win_z - win * 0.5), (win_z + win * 0.5, h.zf)] {
                    lap(x, (a + b) * 0.5, b - a, y, false);
                }
            } else {
                lap(x, h.zm, h.ln, y, false);
            }
        }
        // Astern they leave the doorway free, and forward they run through.
        lap(0.0, h.zf + 0.001 * k, 2.0 * h.hw, y, true);
    }
    for x in [-1.0f32, 1.0] {
        for z in [h.za, h.zf] {
            w.block(
                f.p.cream,
                [0.024 * k, wall_h, 0.024 * k],
                [x * h.hw, (h.base + h.top) * 0.5, z],
            );
        }
    }

    // Lit window bands - no glass volume (#1359 rule 4) - down each side and
    // either side of the door astern.
    for side in [-1.0f32, 1.0] {
        let band = panel(
            [l * 0.006 + 0.012, band_h, win],
            &c.window,
            [side * h.hw, wy, win_z],
            shape::UPRIGHT,
            0.0,
        );
        // The house's light, amid its windows (#1924).
        kids.push(if side < 0.0 {
            lights::cabin(band, [0.0, wy, h.zm])
        } else {
            band
        });
        let x = side * (h.hw + l * 0.003 + 0.006);
        let mut bar = |size: [f32; 3], y: f32, z: f32| {
            w.block(f.p.cream, size.map(|v| v * k), [x, wy + y, win_z + z]);
        };
        let long = win / k;
        let tall = band_h / k;
        bar([0.014, 0.014, long + 0.024], band_h * 0.5, 0.0);
        bar([0.022, 0.012, long + 0.024], -band_h * 0.5, 0.0);
        for z in [-0.5f32, -0.17, 0.17, 0.5] {
            bar([0.012, tall, 0.012], 0.0, z * win);
        }
        // Shutters thrown back, and the box under the sill.
        for e in [-1.0f32, 1.0] {
            w.block(
                f.p.door,
                [0.012 * k, band_h + 0.020 * k, 0.050 * k],
                [
                    x + side * 0.001 * k,
                    wy,
                    win_z + e * (win * 0.5 + 0.034 * k),
                ],
            );
        }
        let sill = Vec3::new(x + side * 0.018 * k, wy - band_h * 0.5 - 0.034 * k, win_z);
        w.put(
            &boat_loads::window_box(f.p.door, long * 0.94, f.kind.trade.flowers()).scaled(k),
            sill,
            Quat::from_rotation_y(side * FRAC_PI_2),
        );
    }

    // The way in: a dark doorway, its frame, and the door itself standing
    // open, a pane cut in it.
    let [door_w, door_h] = [h.hw * 0.56, wall_h * 0.84];
    let foot = h.base + 0.010 * k;
    let z = h.za - 0.006 * k;
    w.block(
        stock::SHADE,
        [door_w, door_h, 0.014 * k],
        [0.0, foot + door_h * 0.5, z],
    );
    for side in [-1.0f32, 1.0] {
        w.block(
            f.p.cream,
            [0.018 * k, door_h + 0.018 * k, 0.026 * k],
            [side * (door_w * 0.5 + 0.007 * k), foot + door_h * 0.5, z],
        );
    }
    w.block(
        f.p.cream,
        [door_w + 0.044 * k, 0.018 * k, 0.030 * k],
        [0.0, foot + door_h + 0.007 * k, z],
    )
    .block(
        f.p.wood,
        [door_w + 0.050 * k, 0.018 * k, 0.050 * k],
        [0.0, foot, z - 0.014 * k],
    );
    let mut leaf = Work::new();
    let t = 0.014 * k;
    leaf.block(f.p.door, [door_w, door_h, t], [door_w * 0.5, 0.0, 0.0])
        .block(
            f.p.cream,
            [door_w * 0.62, door_h * 0.30, t + 0.006 * k],
            [door_w * 0.5, door_h * 0.24, 0.0],
        )
        .block(
            f.p.cream,
            [door_w * 0.62, door_h * 0.30, t + 0.004 * k],
            [door_w * 0.5, -door_h * 0.20, 0.0],
        )
        .block(
            f.p.door,
            [door_w * 0.46, door_h * 0.22, t + 0.010 * k],
            [door_w * 0.5, -door_h * 0.20, 0.0],
        )
        .drum(
            stock::BRASS,
            [0.010 * k, 0.040 * k],
            [door_w * 0.88, 0.0, 0.0],
            fp4(Quat::from_rotation_x(FRAC_PI_2)),
            0.0,
        );
    // Hung on the port side of the doorway and thrown wide open.
    w.put(
        &leaf,
        Vec3::new(
            -door_w * 0.5 - 0.006 * k,
            foot + door_h * 0.5 + 0.004 * k,
            z - 0.012 * k,
        ),
        Quat::from_rotation_y(2.05),
    );
    for side in [-1.0f32, 1.0] {
        let [x, wide] = [side * h.hw * 0.68, h.hw * 0.38];
        kids.push(panel(
            [wide, band_h, 0.012 + l * 0.004],
            &c.window,
            [x, wy, h.za],
            shape::UPRIGHT,
            0.0,
        ));
        let z = h.za - l * 0.002 - 0.008 * k;
        for y in [-0.5f32, 0.5] {
            w.block(
                f.p.cream,
                [wide + 0.024 * k, 0.012 * k, 0.018 * k],
                [x, wy + y * band_h, z],
            );
        }
        for e in [-0.5f32, 0.0, 0.5] {
            w.block(
                f.p.cream,
                [0.011 * k, band_h, 0.016 * k],
                [x + e * wide, wy, z],
            );
        }
        for i in 0..boards {
            let y = row(i);
            if (y - wy).abs() < (high + band_h) * 0.5 {
                continue;
            }
            let inner = door_w * 0.5 + 0.014 * k;
            w.block_turned(
                light,
                [h.hw - inner, high * 1.04, 0.012 * k],
                [side * (h.hw + inner) * 0.5, y, h.za - 0.001 * k],
                fp4(Quat::from_rotation_x(0.10)),
            );
        }
    }
}

/// A turned stovepipe up through the roof, bored open at the top - the Steam
/// mount - knocked `lean` radians askew on a battered scow, with a flashing
/// at its foot and a hat held clear of its mouth on three wires.
pub(super) fn stovepipe(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit, lean: f32) {
    let k = f.k;
    let (foot, height, r) = f.house.stovepipe(f.hull);
    kids.push(turned(
        &[
            (r, 0.0),
            (r, height * 0.90),
            (r * 1.55, height * 0.97),
            (r * 1.55, height),
        ],
        12,
        false,
        &f.c.iron,
        foot,
        quat_z(lean),
        0.62,
    ));
    let mut hat = Work::new();
    for i in 0..3 {
        let a = i as f32 * TAU / 3.0;
        let [x, z] = [r * 1.42 * a.cos(), r * 1.42 * a.sin()];
        hat.bar(
            f.p.iron,
            [x, height * 0.93, z],
            [x, height + 0.046 * k, z],
            0.007 * k,
        );
    }
    hat.drum(
        f.p.iron,
        [r * 2.3, 0.034 * k],
        [0.0, height + 0.058 * k, 0.0],
        UPRIGHT,
        0.82,
    );
    for y in [0.30f32, 0.62] {
        hat.drum(
            f.p.iron,
            [r * 1.12, 0.016 * k],
            [0.0, height * y, 0.0],
            UPRIGHT,
            0.0,
        );
    }
    // The seam it was rolled up along, which its bands close.
    hat.bar(
        f.p.iron,
        [r, height * 0.24, 0.0],
        [r, height * 0.93, 0.0],
        0.009 * k,
    );
    w.put(&hat, Vec3::from(foot), Quat::from_rotation_z(lean));
    w.drum(
        stock::BRASS,
        [r * 2.0, 0.030 * k],
        [foot[0], foot[1] + 0.024 * k, foot[2]],
        UPRIGHT,
        0.35,
    );
}
