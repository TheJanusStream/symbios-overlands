//! The junk's battened lug rig: two masts on every seed and a mizzen at
//! Ornate, every sail laid out as a fan of battens with matting between them.
//!
//! # A panel is folded cloth
//!
//! Between two battens the matting bellies out to leeward and draws in from
//! the leech, so each panel is two flat sheets that meet at a fold half way
//! up. The fold stands out in proportion to the panel's height, which grows
//! aft as the fan opens, and so both sheets stay flat: two lines through one
//! point share a plane. That is what gives her the ribbed, scalloped sail no
//! other boat of the fleet has.
//!
//! # A sail is laid leapfrog
//!
//! The battens fan as the sections of a swept lens would, square to a midline
//! that curves forward. It is laid LEAPFROG - each station two steps along
//! the normal to the chord wanted at the station between,
//! `M[i+1] = M[i-1] + 2 ds n[i]`, and the first a single step,
//! `M[1] = M[0] + ds n[0]` - so that each station's chord IS a batten and the
//! luff is one straight line.
//!
//! The step is solved in closed form, not searched: every chord's direction
//! is a difference of the midline, each `ds` times a fixed vector, so the
//! directions do not move with `ds` and every half-chord - and so the peak -
//! is linear in it. Two layouts give the line and the third lands the peak
//! on its height. They are laid at 1 and 2, never 0: at 0 every tangent is
//! a zero vector.
//!
//! # One point on the cloth
//!
//! The boom, the yard, the battens, the matting and the sheets all go through
//! [`Sail::point`]. A raked sail is LAID OUT raked by its own frame.
//!
//! # Each rig resolved by its top
//!
//! A yard's peak is the highest thing a junk carries, so it is what the
//! air-draft cap is resolved against: the sloop's rule (#1366). A sail the
//! cap leaves short keeps its shape - it flattens to a lower aspect before
//! its foot shrinks - so a big hull under the cap carries a smaller rig
//! rather than a sail too flat for its own fan (the 4.4 m corner's mizzen
//! folded its yard under its tack before this).

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::seeded_defaults::WearTier;

use super::super::super::craftwork::{
    UPRIGHT, Work, along,
    boat_loads::{self, facet},
    ropework, stock,
};
use super::super::profile::HullProfile;
use super::super::{AIR_DRAFT_CAP, AIR_DRAFT_MARGIN, hover};
use super::hull::{deck_level, deck_y};
use super::{Fit, Shore};

/// The main rig's top over the waterline as a fraction of the length,
/// before the air-draft cap has its say.
const TOP_PER_LOA: f32 = 0.86;

/// A mast's radius at its heel, the yard's and the boom's, and a batten's,
/// as fractions of the length.
const MAST_R: f32 = 0.013;
const SPAR_R: f32 = 0.0080;
const BATTEN_R: f32 = 0.0060;

/// A worn mainsail's replaced panel lies between battens 3 and 4, and a
/// battered one's torn-out panel between battens 2 and 3.
const PATCH: usize = 3;
const TORN: usize = 2;

/// One sail's design. Lengths are fractions of the hull's.
struct Spec {
    /// The mast's station.
    zf: f32,
    /// The foot - the boom's length - and the share of it forward of the
    /// mast: a balanced lug.
    foot: f32,
    fwd: f32,
    /// How far every point of the boom clears the sheer under it.
    clear: f32,
    /// The share of the rig's top this sail's peak may reach.
    share: f32,
    /// Height over foot wanted, and the least it flattens to under the cap
    /// before its foot shrinks.
    aspect: f32,
    min_aspect: f32,
    /// Stations - the boom, the battens and the yard - and the fan: the
    /// yard's angle over the boom's in degrees, and the power it is laid
    /// by, near parallel low and fanning in the head.
    n: usize,
    peak: f32,
    fan: f32,
    /// The mast's forward rake in degrees.
    rake: f32,
    /// Which side of its mast the sail hangs (`+1` starboard), the mast's
    /// station athwartships as a fraction of the half-beam, and its radius
    /// over a mainmast's.
    side: f32,
    mast_x: f32,
    r: f32,
}

/// The mainsail: seven stations, 30 degrees of fan, on a mast a little
/// abaft amidships.
const MAIN: Spec = Spec {
    zf: -0.020,
    foot: 0.52,
    fwd: 0.24,
    clear: 0.030,
    share: 1.00,
    aspect: 1.30,
    min_aspect: 0.70,
    n: 7,
    peak: 30.0,
    fan: 1.8,
    rake: 0.0,
    side: 1.0,
    mast_x: 0.0,
    r: 1.0,
};

/// The foresail: six stations, 26 degrees, on a mast raked forward over her
/// bow.
const FORE: Spec = Spec {
    zf: 0.340,
    foot: 0.33,
    fwd: 0.26,
    clear: 0.030,
    share: 0.80,
    aspect: 1.70,
    min_aspect: 0.80,
    n: 6,
    peak: 26.0,
    fan: 1.8,
    rake: 9.0,
    side: 1.0,
    mast_x: 0.0,
    r: 1.0,
};

/// Ornate's mizzen: a small third sail stepped on the poop to port of the
/// tiller, overhanging the transom, on a mast 0.7 of the others'.
const MIZZEN: Spec = Spec {
    zf: -0.395,
    foot: 0.20,
    fwd: 0.26,
    clear: 0.030,
    share: 0.60,
    aspect: 1.35,
    min_aspect: 0.80,
    n: 5,
    peak: 24.0,
    fan: 1.6,
    rake: 0.0,
    side: -1.0,
    mast_x: -0.50,
    r: 0.70,
};

/// One battened lug sail: `n` stations, each a CHORD from the luff to the
/// leech - station 0 the boom, `n - 1` the yard, the rest battens.
///
/// Laid out in its OWN frame - `z` forward, `y` up, the tack at the origin,
/// the luff the line `z = 0`, upright - and turned into the root frame by
/// its rake about the tack, which keeps every chord perpendicular to its
/// tangent.
pub(super) struct Sail {
    n: usize,
    foot: f32,
    /// The mast's rake (radians), and the x of the sail's plane.
    rake: f32,
    x: f32,
    /// The tack in the root frame, `(z, y)`.
    tack: (f32, f32),
    /// The share of the foot forward of the mast, the mast's x, and its
    /// radius over a mainmast's.
    fwd: f32,
    mast_x: f32,
    mast_r: f32,
    /// Each chord's angle over the boom's (radians).
    theta: Vec<f32>,
    /// Each half-chord, and each luff end in the sail's own frame.
    half: Vec<f32>,
    own_luff: Vec<[f32; 2]>,
    own_leech: Vec<[f32; 2]>,
    /// Each chord's two ends, in the root frame.
    luff: Vec<[f32; 3]>,
    leech: Vec<[f32; 3]>,
}

impl Sail {
    /// The sail `spec` describes, set on its tack with its peak at `top`
    /// over the waterline.
    fn new(spec: &Spec, tack: (f32, f32), x: f32, foot: f32, top: f32, mast_x: f32) -> Self {
        let n = spec.n;
        let peak = spec.peak.to_radians();
        let theta = (0..n)
            .map(|i| peak * (i as f32 / (n - 1) as f32).powf(spec.fan))
            .collect();
        let mut s = Self {
            n,
            foot,
            rake: spec.rake.to_radians(),
            x,
            tack,
            fwd: spec.fwd,
            mast_x,
            mast_r: spec.r,
            theta,
            half: Vec::with_capacity(n),
            own_luff: Vec::with_capacity(n),
            own_leech: Vec::with_capacity(n),
            luff: Vec::new(),
            leech: Vec::new(),
        };
        // The peak's height is linear in the step: lay it twice and solve.
        s.lay(1.0);
        let y1 = s.world(s.own_leech[n - 1])[1];
        s.lay(2.0);
        let y2 = s.world(s.own_leech[n - 1])[1];
        s.lay(1.0 + (top - y1) / (y2 - y1));
        debug_assert!(
            s.half.iter().all(|&r| r > 0.0),
            "the midline crossed the luff: the sail is too tall for its foot"
        );
        s.luff = s.own_luff.iter().map(|&p| s.world(p)).collect();
        s.leech = s.own_leech.iter().map(|&p| s.world(p)).collect();
        s
    }

    /// Lay the midline leapfrog at step `ds` (see the module docs), and read
    /// each chord off it: perpendicular to the midline there - at the ends
    /// the one-sided difference -
    /// with its forward end on the luff.
    fn lay(&mut self, ds: f32) {
        let n = self.n;
        let normal: Vec<[f32; 2]> = self.theta.iter().map(|a| [a.sin(), a.cos()]).collect();
        let mut m = Vec::with_capacity(n);
        m.push([-self.foot * 0.5, 0.0]);
        m.push([m[0][0] + ds * normal[0][0], m[0][1] + ds * normal[0][1]]);
        for i in 1..n - 1 {
            m.push([
                m[i - 1][0] + 2.0 * ds * normal[i][0],
                m[i - 1][1] + 2.0 * ds * normal[i][1],
            ]);
        }
        self.half.clear();
        self.own_luff.clear();
        self.own_leech.clear();
        for i in 0..n {
            let d = if i == 0 {
                [m[1][0] - m[0][0], m[1][1] - m[0][1]]
            } else if i == n - 1 {
                [m[n - 1][0] - m[n - 2][0], m[n - 1][1] - m[n - 2][1]]
            } else {
                [
                    (m[i + 1][0] - m[i - 1][0]) * 0.5,
                    (m[i + 1][1] - m[i - 1][1]) * 0.5,
                ]
            };
            let k = d[0].hypot(d[1]);
            // The chord, luff to leech: aft and up.
            let (cz, cy) = (-d[1] / k, d[0] / k);
            // Its forward end on the luff, the line z = 0.
            let r = m[i][0] / cz;
            self.half.push(r);
            self.own_luff.push([m[i][0] - r * cz, m[i][1] - r * cy]);
            self.own_leech.push([m[i][0] + r * cz, m[i][1] + r * cy]);
        }
    }

    /// A point `[z, y]` of the sail's own frame in the root frame: turned by
    /// the rake about the tack (the luff leans forward), on the sail's plane.
    fn world(&self, [z, y]: [f32; 2]) -> [f32; 3] {
        let (s, c) = self.rake.sin_cos();
        [
            self.x,
            self.tack.1 - z * s + y * c,
            self.tack.0 + z * c + y * s,
        ]
    }

    /// The point `f` along chord `i`, luff (0) to leech (1), in the root
    /// frame - on the cloth's mid-plane. The ONE point-on-the-cloth function:
    /// every batten, the boom and the yard are placed through it.
    fn point(&self, i: usize, f: f32) -> [f32; 3] {
        let (a, b) = (self.luff[i], self.leech[i]);
        std::array::from_fn(|k| a[k] + (b[k] - a[k]) * f)
    }

    /// The mast's axis at height `y` of the sail's own frame: `fwd` of the
    /// foot abaft the luff and parallel to it, on its own station
    /// athwartships - the centreline but for the mizzen's. The sail hangs a
    /// heel's mast radius and less than half a batten radius to one side, so
    /// the boom overlaps the mast by construction, and each batten is seated
    /// at its own height ([`Self::batten_x`]).
    fn mast_at(&self, y: f32) -> [f32; 3] {
        let p = self.world([-self.fwd * self.foot, y]);
        [self.mast_x, p[1], p[2]]
    }

    /// Where batten `i` stands athwartships: a mast radius and less than half
    /// a batten radius to the sail's side of the mast, as the cloth stands -
    /// but at the mast's radius where THAT batten crosses it, on the mast
    /// line `heel` to `head` that `mast_line` draws.
    ///
    /// The cloth hangs at the heel's radius, and the mast tapers to 62 % of
    /// that at its head, so a batten laid in the cloth's plane stood clear of
    /// the mast above the lower few - a battered sail's upper half, cut from
    /// the lower by its lost panel, hung from nothing (#1393). Seated at its
    /// own height a batten overlaps the mast by most of its radius at every
    /// height, and stays proud of the cloth on the mast's side by under a
    /// batten radius at the head.
    fn batten_x(&self, i: usize, l: f32, (heel, head): ([f32; 3], [f32; 3])) -> f32 {
        // Where the chord crosses the mast, seen down the athwartships axis.
        let (a, e) = (self.luff[i], self.leech[i]);
        let (cz, cy) = (e[2] - a[2], e[1] - a[1]);
        let (mz, my) = (head[2] - heel[2], head[1] - heel[1]);
        let det = cz * my - cy * mz;
        if det.abs() < 1e-9 {
            return self.x;
        }
        let u = ((a[1] - heel[1]) * cz - (a[2] - heel[2]) * cy) / det;
        let r = l * self.mast_r * (MAST_R + (0.008 - MAST_R) * u.clamp(0.0, 1.0));
        self.mast_x + self.side() * (r + l * BATTEN_R * 0.4)
    }

    /// The side of its mast the sail hangs on, which is its lee.
    fn side(&self) -> f32 {
        (self.x - self.mast_x).signum()
    }

    /// The highest point of the rig on this sail: the yard's peak end.
    pub(super) fn top(&self) -> f32 {
        self.leech[self.n - 1][1].max(self.luff[self.n - 1][1])
    }
}

/// The sails for this hull - the main and the fore, and the mizzen when
/// asked - each resolved against the air-draft cap by the TOP of the rig,
/// the yard's peak, never a masthead (Rig::new's rule, #1366).
///
/// Each sail is a fixed point of SIX rounds over its tack's height, its foot
/// and its height, from a tack on the waterline and the full foot: the
/// tack stands where every point of the boom clears the sheer under it, the
/// room left under the top sets the height, and a sail short of room
/// flattens to its least aspect before its foot shrinks.
pub(super) fn design(hull: &HullProfile, mizzen: bool) -> Vec<Sail> {
    let l = hull.loa;
    let top = (l * TOP_PER_LOA).min(AIR_DRAFT_CAP - hover(hull.draft) - AIR_DRAFT_MARGIN);
    let specs: &[&Spec] = if mizzen {
        &[&MAIN, &FORE, &MIZZEN]
    } else {
        &[&MAIN, &FORE]
    };
    specs
        .iter()
        .map(|spec| {
            let rake = spec.rake.to_radians();
            let (s, c) = rake.sin_cos();
            let zm = spec.zf * l;
            let full = spec.foot * l;
            let (mut foot, mut height) = (full, 0.0);
            let (mut tack_z, mut tack_y) = (0.0, 0.0);
            for _ in 0..6 {
                // The mast crosses the boom this far along; the tack is `fwd`
                // of the foot ahead of it.
                let mast_boom_z = zm + (tack_y - deck_level(hull, zm)) * rake.tan();
                tack_z = mast_boom_z + spec.fwd * foot * c;
                tack_y = (0..9)
                    .map(|k| {
                        let zl = -foot * k as f32 / 8.0;
                        hull.sheer_z(tack_z + zl * c) + l * spec.clear + zl * s
                    })
                    .fold(f32::NEG_INFINITY, f32::max);
                let room = top * spec.share - tack_y;
                (foot, height) = if room >= spec.aspect * full {
                    (full, spec.aspect * full)
                } else if room >= spec.min_aspect * full {
                    (full, room)
                } else {
                    (room / spec.min_aspect, room)
                };
            }
            let mast_x = spec.mast_x * hull.half_beam_at(zm);
            let x = mast_x + spec.side * (l * MAST_R * spec.r + l * BATTEN_R * 0.4);
            Sail::new(spec, (tack_z, tack_y), x, foot, tack_y + height, mast_x)
        })
        .collect()
}

/// The highest point of the rig every junk stands - the main and the fore,
/// never the Ornate mizzen, so a mount read off it no tier moves.
pub(super) fn standing_top(hull: &HullProfile) -> f32 {
    design(hull, false)
        .iter()
        .map(Sail::top)
        .fold(f32::NEG_INFINITY, f32::max)
}

/// A mast: its heel bedded in the crowned deck under it - found along the
/// mast's own axis in four rounds, since a raked mast's station moves with
/// its height - and its head a hand over the luff's top, where the halyard's
/// block would be.
fn mast_line(hull: &HullProfile, s: &Sail) -> ([f32; 3], [f32; 3]) {
    let l = hull.loa;
    let mut y = 0.0;
    for _ in 0..4 {
        let p = s.mast_at(y);
        y += (deck_y(hull, p[2], p[0]) - l * 0.006) - p[1];
    }
    (s.mast_at(y), s.mast_at(s.own_luff[s.n - 1][1] + l * 0.045))
}

/// How much a mast has thinned at its head.
const MAST_TAPER: f32 = 0.38;

/// How far a panel's fold stands to leeward and how far its leech and its luff
/// draw in there, over the panel's own height at the place.
const BULGE: f32 = 0.17;
const DRAWN_IN: [f32; 2] = [0.05, 0.15];

/// How far the streamer's tail trails behind the peak it flies from, over the
/// length: its hoist and its sag stay under the peak, so the cap has nothing
/// to make room for.
const STREAMER: f32 = 0.150;

fn v(p: [f32; 3]) -> Vec3 {
    Vec3::from(p)
}

/// The rig, sail by sail: mast, boom, yard and battens, the matting between
/// them, the lines that work it, and the streamer at the main peak.
pub(super) fn rig(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit, sails: &[Sail]) {
    let (hull, l, k) = (f.hull, f.hull.loa, f.k);
    for (n, s) in sails.iter().enumerate() {
        let (heel, head) = mast_line(hull, s);
        let r = l * MAST_R * s.mast_r;
        w.rod(f.p.spar, heel, head, r, MAST_TAPER);
        // Iron bands, and a gilt truck on the masthead.
        for t in [0.16f32, 0.92] {
            let at = v(heel).lerp(v(head), t);
            let r = r * (1.0 - MAST_TAPER * t) + 0.004 * k;
            w.drum(
                f.p.iron,
                [r, 0.030 * k],
                at.to_array(),
                along(v(head) - v(heel)),
                0.0,
            );
        }
        w.drum(f.p.ring, [r * 0.95, 0.024 * k], head, UPRIGHT, 0.3);
        for i in [0, s.n - 1] {
            let (a, b) = (s.point(i, -0.04), s.point(i, 1.02));
            w.rod(f.p.spar, a, b, l * SPAR_R, 0.15);
            for (e, way) in [(a, v(a) - v(b)), (b, v(b) - v(a))] {
                w.drum(
                    f.p.batten,
                    [l * SPAR_R * 0.98, 0.030 * k],
                    e,
                    along(way),
                    0.0,
                );
            }
        }
        // The battens: bamboo on the mast's side of the cloth, a split lath
        // on the other.
        for i in 1..s.n - 1 {
            let dx = s.batten_x(i, l, (heel, head)) - s.x;
            let on = |f: f32| v(s.point(i, f)) + Vec3::X * dx;
            w.rod(
                f.p.batten,
                on(-0.012).to_array(),
                on(1.012).to_array(),
                l * BATTEN_R,
                0.0,
            );
            let off = Vec3::X * s.side() * 0.004 * k;
            w.rod(
                f.p.batten,
                (v(s.point(i, -0.014)) + off).to_array(),
                (v(s.point(i, 1.016)) + off).to_array(),
                l * BATTEN_R * 0.72,
                0.0,
            );
        }
        cloth(w, f, s, n == 0);
        lines(w, f, s, n, v(head));
    }
    let peak = v(sails[0].point(sails[0].n - 1, 1.02)) - Vec3::Y * 0.030 * k;
    let long = STREAMER * l;
    let what = match f.kind.shore {
        Shore::Isles => boat_loads::carp(f.p.mark, long),
        Shore::Gothic => boat_loads::ribbons([f.p.mark, stock::SHADE], long * 1.1),
        Shore::Temple => boat_loads::plumed([f.p.mark, f.p.ring], long),
    };
    kids.extend(boat_loads::flying(&what, peak));
}

/// The matting of one sail. The MAINSAIL alone carries the wear: a worn one
/// has a panel of new matting, and a battered one has lost most of another,
/// with the sky in the gap.
fn cloth(w: &mut Work, f: &Fit, s: &Sail, main: bool) {
    let lee = Vec3::X * s.side();
    for i in 0..s.n - 1 {
        let torn = main && f.wear == WearTier::Battered && i == TORN;
        let new = main && f.wear != WearTier::Pristine && i == PATCH;
        let coat = match (new, f.p.top, i % 2) {
            (true, ..) => f.p.patch,
            (_, Some(top), _) if i + 2 == s.n => top,
            (.., 0) => f.p.sail,
            _ => f.p.sail_b,
        };
        // The point `up` of the panel and `aft` along it.
        let at = |up: f32, aft: f32| {
            let (a, b) = (v(s.point(i, aft)), v(s.point(i + 1, aft)));
            let tall = b - a;
            let bell = 1.0 - (2.0 * up - 1.0).powi(2);
            let chord = (v(s.point(i, 1.0)) - v(s.point(i, 0.0))).normalize();
            let edge = if aft > 0.5 { -DRAWN_IN[1] } else { DRAWN_IN[0] };
            let fold = BULGE * (1.0 - (2.0 * up - 1.0).abs());
            let drawn = if aft == 0.0 || aft == 1.0 {
                bell * edge
            } else {
                0.0
            };
            a + tall * up + lee * fold * tall.length() + chord * drawn * tall.length()
        };
        // The upper sheet runs a little past the fold, in its own plane:
        // written to the millimetre, two edges that only met would let the
        // light through.
        let lapped = |aft: f32| {
            let (fold, head) = (at(0.5, aft), at(1.0, aft));
            fold + (fold - head).normalize_or_zero() * 0.004
        };
        if torn {
            // What is left of it hangs by its luff in rags.
            let rag = [
                at(0.0, 0.0),
                at(0.0, 0.30),
                at(0.55, 0.13),
                at(0.60, 0.26),
                at(1.0, 0.16),
                at(1.0, 0.0),
            ];
            facet(w, coat, &rag);
            facet(w, coat, &[at(1.0, 0.72), at(0.42, 0.80), at(1.0, 0.86)]);
            continue;
        }
        facet(
            w,
            coat,
            &[
                at(0.0, 0.0),
                at(0.0, 1.0),
                at(0.24, 1.0),
                at(0.5, 1.0),
                at(0.5, 0.0),
            ],
        );
        facet(
            w,
            coat,
            &[
                lapped(0.0),
                lapped(1.0),
                at(0.76, 1.0),
                at(1.0, 1.0),
                at(1.0, 0.0),
            ],
        );
    }
}

/// The lines of one sail: the sheets, one from each batten's leech, that run
/// together in a long block; its tackle to the deck; and the lifts from the
/// masthead that hold the boom.
fn lines(w: &mut Work, f: &Fit, s: &Sail, n: usize, head: Vec3) {
    let (hull, l, k) = (f.hull, f.hull.loa, f.k);
    let side = s.side();
    let clew = v(s.point(0, 1.0));
    // The block, and where on deck its tackle is made fast.
    let (at, foot) = match n {
        0 => {
            let z = hull.transom_z() + 0.010 * l;
            let deck = Vec3::new(
                0.080 * k,
                deck_y(hull, z + 0.05 * l, 0.08 * k),
                z + 0.05 * l,
            );
            (
                Vec3::new(s.x + 0.020 * k, clew.y + 0.120 * l, z + 0.02 * l),
                deck,
            )
        }
        1 => {
            let z = clew.z + 0.005 * l;
            let x = side * 0.20 * k;
            (
                Vec3::new(x * 0.80, clew.y + 0.050 * l, z),
                Vec3::new(x, deck_y(hull, z, x), z - 0.01 * l),
            )
        }
        _ => {
            let z = hull.transom_z() + 0.045 * l;
            let x = s.x + side * 0.06 * k;
            (
                Vec3::new(x, clew.y + 0.080 * l, clew.z + 0.01 * l),
                Vec3::new(x, deck_y(hull, z, x), z),
            )
        }
    };
    for i in 1..s.n - 1 {
        w.line(stock::HEMP, &[v(s.point(i, 1.005)), at], 0.0042 * k);
    }
    w.put(
        &ropework::tackle(f.p.spar, Vec3::ZERO, foot + Vec3::Y * 0.030 * k - at, 2, k),
        at,
        Quat::IDENTITY,
    );
    w.block(
        f.p.iron,
        [0.020 * k, 0.034 * k, 0.020 * k],
        (foot + Vec3::Y * 0.010 * k).to_array(),
    );
    let off = Vec3::X * side * l * SPAR_R * 0.7;
    for t in [0.62f32, 0.96] {
        w.line(
            f.p.tar,
            &[head - Vec3::Y * 0.02 * k, v(s.point(0, t)) - off],
            0.0042 * k,
        );
    }
}
