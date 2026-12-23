//! The tug's works, forward of amidships - which is what makes her a tug
//! beside the scow's house aft: the engine casing on the deck, the
//! wheelhouse on its fore end under an overhanging roof, and the tall raked
//! funnel abaft that, turned. Every part of them, and every mount over them,
//! reads one [`Works`].

use crate::pds::avatar::default_visuals::lights;
use crate::pds::generator::Generator;
use crate::seeded_defaults::WearTier;

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::{Quat, Vec3};

use super::super::super::common::{cuboid, prim, quat_x};
use super::super::super::craftwork::machine_loads::{self as goods, OXBLOOD, dimmed};
use super::super::super::craftwork::{Grain, UPRIGHT as LEVEL, Work, along, device, stock};
use super::super::TugColours;
use super::super::profile::HullProfile;
use super::super::shape::{UPRIGHT, panel, turned};
use super::Fit;
use super::hull::{deck_edge, deck_y};

/// The engine casing, aft end to fore end, and the wheelhouse on the
/// casing's fore end, as fractions of the length.
const CASING: (f32, f32) = (-0.200, 0.240);
const WHEELHOUSE: (f32, f32) = (0.080, 0.240);

/// The casing's height over the deck at its after end, as a fraction of the
/// length, and its half-width over the deck's.
const CASING_H: f32 = 0.060;
const CASING_HALF: f32 = 0.66;

/// The wheelhouse walls' height, as a fraction of the length, and their
/// half-width over the casing's.
const WH_H: f32 = 0.105;
const WH_HALF: f32 = 0.95;

/// Where the funnel's foot stands, its height and its barrel's radius, as
/// fractions of the length, and how far it rakes aft (rad).
const FUNNEL_ZF: f32 = -0.020;
const FUNNEL_H: f32 = 0.300;
const FUNNEL_R: f32 = 0.050;
const FUNNEL_RAKE: f32 = 0.16;

/// The company band's lower and upper edges, as fractions of the funnel's
/// height - under the soot at every wear.
const BAND: (f32, f32) = (0.46, 0.58);

/// Where the casing, the wheelhouse and the funnel stand: every part of
/// them, and every mount over them, reads these.
pub(super) struct Works {
    /// The casing's after end and its middle.
    pub(super) za: f32,
    pub(super) zm: f32,
    /// The casing's length (m).
    ln: f32,
    /// The casing's half-width (m).
    pub(super) hw: f32,
    /// The casing's floor, bedded under the deck, and its top.
    pub(super) base: f32,
    pub(super) top: f32,
    /// The wheelhouse's after and fore ends, its walls' half-width and its
    /// walls' top.
    pub(super) wa: f32,
    pub(super) wf: f32,
    pub(super) whw: f32,
    pub(super) wtop: f32,
    /// The funnel's foot on the casing, its height and its barrel's radius.
    pub(super) funnel_foot: [f32; 3],
    pub(super) funnel_h: f32,
    pub(super) funnel_r: f32,
}

impl Works {
    pub(super) fn new(hull: &HullProfile) -> Self {
        let l = hull.loa;
        let (za, zf) = (CASING.0 * l, CASING.1 * l);
        let zm = (za + zf) * 0.5;
        let hw = [za, zm, zf]
            .into_iter()
            .map(|z| deck_edge(hull, z))
            .fold(f32::INFINITY, f32::min)
            * CASING_HALF;
        // The deck under it follows the sheer; the box's floor is bedded
        // under the deck at the casing's lowest wall foot, and its top is
        // level, measured from the after end.
        let foot = [za, zm, zf]
            .into_iter()
            .map(|z| deck_y(hull, z, hw))
            .fold(f32::INFINITY, f32::min);
        let top = deck_y(hull, za, hw) + l * CASING_H;
        Self {
            za,
            zm,
            ln: zf - za,
            hw,
            base: foot - l * 0.008,
            top,
            wa: WHEELHOUSE.0 * l,
            wf: WHEELHOUSE.1 * l,
            whw: hw * WH_HALF,
            wtop: top + l * WH_H,
            funnel_foot: [0.0, top - l * 0.010, FUNNEL_ZF * l],
            funnel_h: l * FUNNEL_H,
            funnel_r: l * FUNNEL_R,
        }
    }

    /// The wheelhouse's middle, fore and aft.
    pub(super) fn wheelhouse_zm(&self) -> f32 {
        (self.wa + self.wf) * 0.5
    }

    /// A point `h` up the funnel's raked axis.
    fn funnel_point(&self, h: f32) -> [f32; 3] {
        let [x, y, z] = self.funnel_foot;
        [x, y + FUNNEL_RAKE.cos() * h, z - FUNNEL_RAKE.sin() * h]
    }

    /// The funnel's mouth - the same function's point at the full height,
    /// rake included, which is where her steam and her embers leave it.
    pub(super) fn mouth(&self) -> [f32; 3] {
        self.funnel_point(self.funnel_h)
    }
}

/// The engine casing: a Bevel box on the deck from abaft the funnel to under
/// the wheelhouse, and its top, a deck in the roof's colour a hair proud.
pub(super) fn casing(kids: &mut Vec<Generator>, hull: &HullProfile, c: &TugColours, w: &Works) {
    let l = hull.loa;
    kids.push(panel(
        [w.hw * 2.0, w.top - w.base, w.ln],
        &c.house,
        [0.0, (w.base + w.top) * 0.5, w.zm],
        UPRIGHT,
        l * 0.016,
    ));
    kids.push(panel(
        [w.hw * 2.0 - l * 0.006, l * 0.010, w.ln - l * 0.006],
        &c.roof,
        [0.0, w.top + l * 0.001, w.zm],
        UPRIGHT,
        l * 0.014,
    ));
}

/// What is worked into the casing: angle iron up its corners, two ports a
/// side, a hand rail along its top, a skylight where no boat stands, and the
/// kettle.
pub(super) fn casing_trim(w: &mut Work, f: &Fit, skylight: bool) {
    let (p, k, o) = (f.p, f.k, &f.works);
    let l = f.hull.loa;
    let v = Vec3::new;
    let (aft, fore) = (o.za, o.za + o.ln);
    for x in [-1.0f32, 1.0] {
        for z in [aft, fore] {
            let side = if z < o.zm { -1.0 } else { 1.0 };
            w.block(
                p.house.shade(0.85),
                [0.034 * k, o.top - o.base, 0.034 * k],
                [
                    x * (o.hw - 0.013 * k),
                    (o.top + o.base) / 2.0 - 0.006 * k,
                    z - side * 0.013 * k,
                ],
            );
        }
        // Ports: a brass ring round dark glass, and a rivet between.
        let turn = Quat::from_rotation_y(x * FRAC_PI_2);
        for zf in [-0.150f32, -0.075, 0.005] {
            let y = o.top - 0.024 * l;
            let mut port = Work::new();
            port.annulus(p.brass, [0.0155 * l, 0.0065 * l, 0.018 * k], 10, 0.0)
                .coin(dimmed(p.glass, 0.35), [0.014 * l, 0.010 * k], [0.0; 3]);
            w.put(&port, v(x * o.hw, y, zf * l), turn);
        }
        // The rail, on four posts, short of the wheelhouse.
        let y = o.top + 0.030 * l;
        let rx = x * (o.hw - 0.012 * k);
        let ends = [aft + 0.010 * l, o.wa - 0.004 * l];
        w.bar(p.brass, [rx, y, ends[0]], [rx, y, ends[1]], 0.009 * k);
        for i in 0..5 {
            let z = ends[0] + (ends[1] - ends[0]) * i as f32 / 4.0;
            w.bar(
                p.brass,
                [rx, o.top - 0.004, z],
                [rx, y + 0.004 * k, z],
                0.009 * k,
            );
        }
    }
    if skylight {
        let z = -0.140 * l;
        let turned = |side: f32| Quat::from_rotation_z(-side * 0.55);
        w.block(
            p.house.shade(0.85),
            [0.115 * l, 0.022 * l, 0.092 * l],
            [0.0, o.top + 0.010 * l, z],
        );
        for side in [-1.0f32, 1.0] {
            let at = v(side * 0.029 * l, o.top + 0.033 * l, z);
            w.block_turned(
                p.wood,
                [0.068 * l, 0.007 * l, 0.092 * l],
                at.to_array(),
                super::super::super::craftwork::fp4(turned(side)),
            );
            for i in 0..3 {
                let along = (i as f32 - 1.0) * 0.028 * l;
                let pane = at + turned(side) * v(0.0, 0.0035 * l, along);
                w.block_turned(
                    dimmed(p.glass, 0.45),
                    [0.050 * l, 0.004 * l, 0.021 * l],
                    pane.to_array(),
                    super::super::super::craftwork::fp4(turned(side)),
                );
            }
        }
    }
    // The kettle keeps warm on the casing, by the funnel; and a mug.
    let at = v(0.70 * o.hw, o.top - 0.004 * k, -0.072 * l);
    w.put(
        &goods::kettle(OXBLOOD).scaled(k * 1.15),
        at,
        Quat::from_rotation_y(0.9),
    )
    .put(
        &goods::mug(stock::LIME).scaled(k * 1.15),
        at + v(-0.050 * k, 0.0, -0.105 * k),
        Quat::from_rotation_y(2.4),
    );
}

/// How far up the wheelhouse's walls are planked; over that she is open
/// between her posts, or glazed.
const DADO: f32 = 0.50;

/// The wheelhouse on the casing's fore end: planked to the elbow, posts to
/// the roof, a sliding sash in every opening - some shut and lit, some run
/// back - and inside what a helmsman wants: a wheel, a compass, a stool and
/// a lamp.
pub(super) fn wheelhouse(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit) {
    let (p, k, c, o) = (f.p, f.k, f.c, &f.works);
    let l = f.hull.loa;
    let v = Vec3::new;
    let ln = o.wf - o.wa;
    let zm = o.wheelhouse_zm();
    let h = o.wtop - o.top;
    let over = l * 0.014;
    kids.push(panel(
        [o.whw * 2.0 + over * 2.0, l * 0.012, ln + over * 2.0],
        &c.roof,
        [0.0, o.wtop + l * 0.004, zm],
        UPRIGHT,
        l * 0.020,
    ));
    // The lamp under the roof: her light, amid her windows (#1924).
    let bulb = l * 0.020;
    let lamp = prim(
        cuboid([bulb; 3], c.window.clone()),
        [0.0, o.wtop - bulb * 0.4, zm],
        super::super::super::common::id_quat(),
    );
    kids.push(lights::cabin(lamp, [0.0, o.wtop - bulb * 1.4, zm]));
    // A second roof over the first, and its edge.
    w.block(
        p.roof,
        [o.whw * 1.70, 0.012 * l, ln * 0.86],
        [0.0, o.wtop + 0.014 * l, zm],
    );
    let boards = p.house.grained(Grain::Boards);
    let (low, sill) = (o.top - 0.003 * l, o.top + h * DADO);
    let t = 0.020 * k;
    let post = 0.026 * k;
    // The walls to the sill: front, sides, and the back with a doorway in it.
    let mid = (low + sill) / 2.0;
    let wall = sill - low;
    w.block(boards, [o.whw * 2.0, wall, t], [0.0, mid, o.wf - t / 2.0]);
    for x in [-1.0f32, 1.0] {
        w.block(boards, [t, wall, ln], [x * (o.whw - t / 2.0), mid, zm]);
        w.block(
            boards,
            [o.whw * 0.62, wall, t],
            [x * o.whw * 0.69, mid, o.wa + t / 2.0],
        );
    }
    // The sill, all round but the doorway, and the posts.
    let cap = [0.040 * k, 0.014 * k];
    let y = sill + cap[1] * 0.3;
    w.block(
        p.wood,
        [o.whw * 2.0 + cap[0], cap[1], cap[0]],
        [0.0, y, o.wf],
    );
    for x in [-1.0f32, 1.0] {
        w.block(p.wood, [cap[0], cap[1], ln], [x * o.whw, y, zm])
            .block(
                p.wood,
                [o.whw * 0.64, cap[1], cap[0]],
                [x * o.whw * 0.69, y, o.wa],
            );
    }
    let tall = [sill - 0.01 * k, o.wtop + 0.002 * l];
    let mut stand = |x: f32, z: f32, from: f32| {
        w.block(
            p.wood,
            [post, tall[1] - from, post],
            [x, (tall[1] + from) / 2.0, z],
        );
    };
    let (xs, za, zf) = (o.whw - post / 2.0, o.wa + post / 2.0, o.wf - post / 2.0);
    for x in [-1.0f32, 1.0] {
        stand(x * xs, za, tall[0]);
        stand(x * xs, zf, tall[0]);
        stand(x * xs, zm, tall[0]);
        stand(x * o.whw * 0.36, zf, tall[0]);
        // The door's posts go down to the casing.
        stand(x * o.whw * 0.38, za, low);
    }
    // The sashes: a frame of brass round lit glass, in the openings that are
    // shut. Each says its middle, its width and which way it looks.
    let high = o.wtop - sill;
    let mut sash = |at: Vec3, wide: f32, turn: f32| {
        let mut s = Work::new();
        s.block(dimmed(p.glass, 0.42), [wide, high, 0.008 * k], [0.0; 3]);
        for e in [-1.0f32, 1.0] {
            s.block(
                p.brass,
                [0.010 * k, high, 0.014 * k],
                [e * (wide / 2.0 - 0.005 * k), 0.0, 0.0],
            )
            .block(
                p.brass,
                [wide, 0.010 * k, 0.014 * k],
                [0.0, e * (high / 2.0 - 0.012 * k), 0.0],
            );
        }
        w.put(&s, at, Quat::from_rotation_y(turn));
    };
    let up = (sill + o.wtop) / 2.0;
    let half = (ln / 2.0) - post;
    for x in [-1.0f32, 1.0] {
        sash(
            v(x * (o.whw - post * 0.45), up, zm + ln * 0.25),
            half,
            FRAC_PI_2,
        );
        sash(
            v(x * o.whw * 0.68, up, o.wf - post * 0.45),
            o.whw * 0.60,
            0.0,
        );
    }
    sash(v(-o.whw * 0.68, up, o.wa + post * 0.45), o.whw * 0.58, 0.0);
    // The wheel on its pedestal, the compass before it, and a stool.
    let floor = o.top + 0.004 * l;
    w.block(
        p.wood,
        [o.whw * 1.86, 0.006 * l, ln * 0.94],
        [0.0, floor, zm],
    );
    let hub = v(0.0, sill + 0.004 * l, o.wf - 0.046 * l);
    w.put(
        &goods::ships_wheel([p.wood, p.brass], 0.034 * l),
        hub,
        Quat::from_rotation_y(PI),
    );
    w.block(
        p.wood,
        [0.030 * k, hub.y - floor, 0.030 * k],
        [0.0, (hub.y + floor) / 2.0, hub.z + 0.022 * k],
    )
    .drum(
        p.brass,
        [0.034 * k, sill - floor + 0.012 * l],
        [
            o.whw * 0.46,
            (sill + floor + 0.012 * l) / 2.0,
            o.wf - 0.034 * l,
        ],
        LEVEL,
        0.12,
    )
    .drum(
        p.wood,
        [0.055 * k, 0.018 * k],
        [-o.whw * 0.10, floor + 0.034 * l, zm - 0.030 * l],
        LEVEL,
        0.0,
    )
    .drum(
        stock::IRON,
        [0.012 * k, 0.036 * l],
        [-o.whw * 0.10, floor + 0.016 * l, zm - 0.030 * l],
        LEVEL,
        0.0,
    );
    // Her mood's figure on the breast of the house, in brass.
    let at = v(0.0, low + wall * 0.52, o.wf + 0.002 * k);
    w.put(
        &device::figure(f.kit.mood, p.brass, wall * 0.36),
        at,
        Quat::IDENTITY,
    );
    // A life ring on either flank of it.
    let mut ring = Work::new();
    ring.annulus(goods::RED, [0.021 * l, 0.010 * l, 0.020 * k], 12, 0.0);
    let mut lash = Work::new();
    lash.block(
        OXBLOOD,
        [0.013 * l, 0.011 * l, 0.024 * k],
        [0.021 * l, 0.0, 0.0],
    );
    ring.dialled(&lash, 4);
    for x in [-1.0f32, 1.0] {
        w.put(
            &ring,
            v(x * (o.whw + 0.006 * k), low + wall * 0.50, zm - ln * 0.20),
            Quat::from_rotation_y(x * FRAC_PI_2),
        );
    }
}

/// How far down the funnel the soot reaches, as a fraction of its height: a
/// worn stack is sooted further down than a clean one.
fn soot_from(wear: WearTier) -> f32 {
    match wear {
        WearTier::Pristine => 0.84,
        WearTier::Worn => 0.72,
        WearTier::Battered => 0.66,
    }
}

/// The tall raked funnel, TURNED - the legacy smokestack's recipe: a fuller
/// base, a tapering barrel and a flared cap. The body in the company colour,
/// the band in the seed's accent, and a black top whose closed cap is the
/// dark mouth; a battered stack has rusted through at its base. All of them
/// on ONE foot and ONE rake, at uniform scale, so every band rakes with the
/// body and the mouth ([`Works::mouth`]) is the same point theirs is.
///
/// Each band's first profile point is a foot ring bedded INSIDE the barrel.
/// Do not tidy it away: the guard samples a turned part as rings at its
/// profile points, and a band standing only proud of the barrel reads to it
/// as floating wherever the barrel's own rings land on the band's edge
/// heights - and on screen it was a centimetre's gap.
pub(super) fn funnel(
    kids: &mut Vec<Generator>,
    hull: &HullProfile,
    c: &TugColours,
    w: &Works,
    wear: WearTier,
) {
    let l = hull.loa;
    let (r, h) = (w.funnel_r, w.funnel_h);
    let e = l * 0.0030;
    let rake = quat_x(-FUNNEL_RAKE);
    kids.push(turned(
        &[
            (r * 1.18, 0.0),
            (r * 1.06, h * 0.10),
            (r, h * 0.30),
            (r * 0.97, h * 0.86),
        ],
        16,
        true,
        &c.funnel,
        w.funnel_foot,
        rake,
        0.0,
    ));
    let foot = r * 0.95;
    kids.push(turned(
        &[
            (foot, h * BAND.0 - e),
            (r + e, h * BAND.0),
            (r * 0.99 + e, h * BAND.1),
        ],
        16,
        false,
        &c.band,
        w.funnel_foot,
        rake,
        0.0,
    ));
    let soot = soot_from(wear);
    kids.push(turned(
        &[
            (foot, h * soot - e),
            (r * 0.99 + e, h * soot),
            (r * 0.975 + e, h * 0.93),
            (r * 1.14, h * 0.975),
            (r * 1.12, h),
        ],
        16,
        false,
        &c.funnel_top,
        w.funnel_foot,
        rake,
        0.0,
    ));
    if wear == WearTier::Battered {
        kids.push(turned(
            &[
                (r * 1.18 + e, 0.0),
                (r * 1.06 + e, h * 0.10),
                (r * 0.998 + e, h * 0.26),
            ],
            16,
            true,
            &c.rust,
            w.funnel_foot,
            rake,
            0.0,
        ));
    }
}

/// What a funnel is dressed with: brass hoops, a whistle on its steam pipe, a
/// ladder up its after side, her figure on either cheek and four stays down
/// to the casing.
pub(super) fn funnel_trim(w: &mut Work, f: &Fit) {
    let (p, k, o) = (f.p, f.k, &f.works);
    let l = f.hull.loa;
    let (r, h) = (o.funnel_r, o.funnel_h);
    let v = Vec3::new;
    let mut t = Work::new();
    let hoop = |t: &mut Work, up: f32, off: f32, high: f32| {
        t.drum(
            p.brass,
            [r * off + 0.004 * k, high * k],
            [0.0, h * up, 0.0],
            LEVEL,
            0.0,
        )
        // A lug inside the barrel: a hoop that only stands proud of it has
        // no point the guard can find in it.
        .block(
            stock::IRON,
            [r * 0.6, high * 0.6 * k, r * 0.6],
            [0.0, h * up, 0.0],
        );
    };
    hoop(&mut t, 0.055, 1.13, 0.020);
    hoop(&mut t, BAND.0 - 0.012, 1.00, 0.013);
    hoop(&mut t, BAND.1 + 0.012, 0.99, 0.013);
    // The ladder, on the after side.
    let back = -r * 1.09;
    for x in [-1.0f32, 1.0] {
        t.bar(
            stock::IRON,
            [x * 0.030 * k, h * 0.10, back - 0.012 * k],
            [x * 0.030 * k, h * 0.80, back - 0.004 * k],
            0.008 * k,
        );
    }
    for i in 0..9 {
        let y = h * (0.13 + 0.08 * i as f32);
        t.block(
            stock::IRON,
            [0.066 * k, 0.008 * k, 0.010 * k],
            [0.0, y, back - 0.010 * k],
        );
    }
    for y in [0.16f32, 0.76] {
        t.block(
            stock::IRON,
            [0.012 * k, 0.012 * k, 0.034 * k],
            [0.030 * k, h * y, back],
        );
    }
    // The whistle, on its pipe up the fore side.
    let front = r * 1.12;
    t.rod(
        p.brass,
        [0.0, 0.0, front + 0.010 * k],
        [0.0, h * 0.80, r + 0.018 * k],
        0.0085 * k,
        0.0,
    )
    .drum(
        p.brass,
        [0.019 * k, 0.060 * k],
        [0.0, h * 0.80 + 0.034 * k, r + 0.020 * k],
        LEVEL,
        0.0,
    )
    .drum(
        stock::SHADE,
        [0.0195 * k, 0.008 * k],
        [0.0, h * 0.80 + 0.018 * k, r + 0.020 * k],
        LEVEL,
        0.0,
    )
    .drum(
        p.brass,
        [0.019 * k, 0.018 * k],
        [0.0, h * 0.80 + 0.072 * k, r + 0.020 * k],
        LEVEL,
        0.7,
    )
    .block(
        stock::IRON,
        [0.012 * k, 0.012 * k, 0.040 * k],
        [0.0, h * 0.68, r + 0.004 * k],
    );
    // Her figure on a round plate on either cheek, under the band: laid on
    // the barrel itself, its outer pieces would curl off and hang clear.
    for x in [-1.0f32, 1.0] {
        let half = r * 0.62;
        let face = r * 1.010;
        t.drum(
            stock::SHADE,
            [half * 1.06, r * 0.30],
            [x * (face - r * 0.15), h * 0.30, 0.0],
            along(Vec3::X * x),
            0.0,
        )
        .put(
            &device::figure(f.kit.mood, p.figure, half),
            v(x * (face + 0.003), h * 0.30, 0.0),
            Quat::from_rotation_y(x * FRAC_PI_2),
        );
    }
    w.put(
        &t,
        Vec3::from(o.funnel_foot),
        Quat::from_rotation_x(-FUNNEL_RAKE),
    );
    // Stays, from a collar under the soot to the casing's edges.
    let head = Vec3::from(o.funnel_point(h * 0.635));
    for x in [-1.0f32, 1.0] {
        for (z, reach) in [(1.0f32, 0.085f32), (-1.0, 0.150)] {
            let from = head + v(x * r * 0.90, 0.0, z * r * 0.36);
            let to = v(
                x * (o.hw - 0.016 * k),
                o.top + 0.002 * l,
                o.funnel_foot[2] + z * reach * l,
            );
            w.bar(stock::IRON, from.to_array(), to.to_array(), 0.0065 * k)
                .drum(
                    stock::IRON,
                    [0.012 * k, 0.016 * k],
                    to.to_array(),
                    along(Vec3::Y),
                    0.0,
                );
        }
    }
}
