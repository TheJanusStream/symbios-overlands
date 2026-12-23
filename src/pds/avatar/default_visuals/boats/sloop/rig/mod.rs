//! The sloop's rigs: five variants over one set of heights, every one of
//! them resolved against the air-draft cap by the RIG'S HIGHEST POINT.
//!
//! # Why the cap is resolved against the top of the rig, not the masthead
//!
//! On the gaff rig the masthead IS the highest point, which is why the rig
//! used to be derived from a `TRUCK_PER_LOA` and nothing else. A gunter's yard
//! and a square topsail's topmast both stand ABOVE the masthead, so a rig that
//! resolved its mast against the cap first and its yard second would sail the
//! yard straight through a gateway lintel - and the cap binds on six of seven
//! surveyed seeds, so that is not a corner case (#1366). Each variant here
//! says how tall its whole rig wants to be ([`Rigging::top_per_loa`]) and
//! where its masthead falls inside that ([`Rigging::truck_of_span`]), and
//! [`Rig::new`] caps the TOP; the masthead is derived from it. A yard over
//! the truck is inside the cap by construction rather than by a constant
//! somebody remembered to subtract.
//!
//! # What is set on them
//!
//! Every sail is one bellied sheet ([`Sail`]), two where it has a peak, laced
//! to its spars with its luff 4 mm off them. All the cordage - shrouds with
//! their ratlines, stays, halyards, the topping lift, the sheets and their
//! tackles, reef points, hoops - is one drawing ([`Aloft::work`]) that goes
//! into one part with the ground tackle.

mod bermuda;
mod cutter;
mod gaff;
mod gunter;
mod square_topsail;

use bevy::math::Vec3;

use crate::pds::generator::Generator;
use crate::pds::texture::SovereignMaterialSettings;
use crate::seeded_defaults::SloopRig;

use super::super::super::common::{id_quat, prim, sweep};
use super::super::super::craftwork::{
    Grain, Work, along, flag, ropework,
    sail::{Corners, Sail, breathing},
    stock,
};
use super::super::profile::HullProfile;
use super::super::{AIR_DRAFT_CAP, AIR_DRAFT_MARGIN, BoatColours, dim, hover};
use super::Paints;
use super::hull::{COCKPIT, on_deck};

/// The gaff rig's highest point - its masthead - as a fraction of the overall
/// length, before the air-draft cap has its say. 0.84 is what the agreed
/// prototype carries at the nominal 2.8 m, and at that size the cap lands on
/// the same number.
const TRUCK_PER_LOA: f32 = 0.84;

/// How far below the head of the spar it flies from the middle of the
/// pennant's hoist is, as a fraction of the overall length - its top edge
/// just under the truck.
const PENNANT_DROP: f32 = 0.0098;

/// Where the shrouds come down on the deck edge, as fractions of the overall
/// length: at the mast and abaft it, never ahead.
const SHROUDS: [f32; 3] = [0.175, 0.105, 0.045];

/// How far to the side of the spars the mainsail and the jib are set, and the
/// staysail to the other (m, on the 2.9 m boat).
const SET: f32 = 0.010;

/// What a rig is set up out of, and into.
pub(super) struct Aloft<'a> {
    pub(super) kids: &'a mut Vec<Generator>,
    /// All her cordage, and what it is made fast to.
    pub(super) work: &'a mut Work,
    pub(super) hull: &'a HullProfile,
    pub(super) c: &'a BoatColours,
    pub(super) p: &'a Paints,
    /// Her size over the 2.9 m boat's.
    pub(super) k: f32,
}

/// One rig variant: how tall it wants to be, and how it is drawn over the
/// heights [`Rig::new`] resolves for it.
pub(super) trait Rigging: Sync {
    /// The rig's highest point as a fraction of the overall length, before
    /// the air-draft cap.
    fn top_per_loa(&self) -> f32 {
        TRUCK_PER_LOA
    }

    /// Where the masthead falls in the span from the mast heel to the top of
    /// the rig: 1.0 for a rig whose highest point IS its masthead.
    fn truck_of_span(&self) -> f32 {
        1.0
    }

    /// How far the boom's after end reaches past the gaff rig's, as a
    /// fraction of the overall length, and how far it rises over its length.
    /// A bermudan main of the same area wants a longer foot.
    fn boom_reach(&self) -> (f32, f32) {
        (0.0, 0.007)
    }

    /// How far up the mast the mainsail is laced to it, over the mast's own
    /// height: to the throat under a gaff, to the heel of a gunter's yard, all
    /// the way on a bermudan.
    fn laced_of_mast(&self) -> f32 {
        0.585
    }

    /// Whether this rig sets a GAFF, and so has a peak - the aft top corner
    /// of the mainsail, and the traditional place for a flag bigger than a
    /// burgee.
    ///
    /// True for the three rigs that draw through [`Rig::gaff`]. The
    /// gunter's yard and the stumpy bermudan's mast carry no peak at all, so
    /// [`Rig::peak_head`] means nothing on them and the Pirate kit steps a
    /// staff at the taffrail instead (#1379). Asked of the rig rather than
    /// measured off its spars: a gunter's yard head stands only 0.03 of her
    /// length abaft the mast, so a geometric test for "a spar ending aft and
    /// high" is a threshold waiting to be wrong.
    fn has_gaff_peak(&self) -> bool {
        true
    }

    /// Draw the rig, and answer the mainsail for what is painted on it.
    fn build(&self, rig: &Rig, a: &mut Aloft) -> Sail;
}

/// The drawing for a rig variant - the one match over [`SloopRig`].
pub(super) fn rigging(r: SloopRig) -> &'static dyn Rigging {
    match r {
        SloopRig::Gaff => &gaff::Gaff,
        SloopRig::GaffCutter => &cutter::GaffCutter,
        SloopRig::Gunter => &gunter::Gunter,
        SloopRig::Bermuda => &bermuda::Bermuda,
        SloopRig::SquareTopsail => &square_topsail::SquareTopsail,
    }
}

/// A spar head a flag can fly from: its height, its station and its radius
/// there.
#[derive(Clone, Copy, Debug)]
pub(super) struct Head {
    pub(super) y: f32,
    pub(super) z: f32,
    pub(super) r: f32,
}

/// A rig's heights, all measured from the design waterline and all resolved
/// against the air-draft cap before anything is drawn.
pub(super) struct Rig {
    loa: f32,
    /// Deck height at the mast step, and the mast station.
    heel: f32,
    mast_z: f32,
    /// The rig's highest point - what the cap is checked against.
    top: f32,
    /// Masthead.
    truck: f32,
    /// Where a gaff meets the mast, where its peak ends up, and where the
    /// forestay and shrouds land.
    throat: f32,
    peak_y: f32,
    peak_z: f32,
    hounds: f32,
    /// Boom: its forward end above the waterline, how far it rises, and its
    /// after end.
    gooseneck: f32,
    boom_rise: f32,
    boom_aft: f32,
    /// Bowsprit end, and the height of the jib's tack on it.
    sprit_z: f32,
    tack_y: f32,
    /// How far up the mast the mainsail is laced to it.
    luff_top: f32,
}

impl Rig {
    pub(super) fn new(hull: &HullProfile, rigging: &dyn Rigging) -> Self {
        let loa = hull.loa;
        let [_, heel, mast_z] = hull.mast_step();
        // The top of the rig is the proportional height OR what the gateway
        // leaves, whichever is less. The cap is an absolute height above the
        // GROUND and the boat floats a quarter of a draft over it, so a bigger
        // hull gets a relatively shorter rig - which is the honest consequence
        // of sailing a model boat through a 2.86 m lintel.
        let top = (loa * rigging.top_per_loa())
            .min(AIR_DRAFT_CAP - hover(hull.draft) - AIR_DRAFT_MARGIN)
            .max(heel + loa * 0.25);
        let truck = heel + (top - heel) * rigging.truck_of_span();
        let span = truck - heel;
        let (reach, boom_rise) = rigging.boom_reach();
        let [_, stem_y, _] = hull.bow_fitting();
        Self {
            loa,
            heel,
            mast_z,
            top,
            truck,
            throat: heel + span * 0.585,
            peak_y: heel + span * 0.936,
            peak_z: -0.143 * loa,
            hounds: heel + span * 0.895,
            gooseneck: heel + loa * 0.065,
            boom_rise: loa * boom_rise,
            boom_aft: -(0.386 + reach) * loa,
            sprit_z: hull.stem_z() + loa * 0.143,
            tack_y: stem_y + loa * 0.011,
            luff_top: heel + span * rigging.laced_of_mast(),
        }
    }

    /// The rig's highest point above the design waterline (m).
    #[cfg(test)]
    pub(super) fn top(&self) -> f32 {
        self.top
    }

    /// The mast's three stations, heel to truck, tapering as it goes.
    ///
    /// A method rather than three literals inside a builder because the spars
    /// that hang off it need to know how thick it is where they meet it, and
    /// a second copy of these numbers is exactly how a gaff ends up clear of
    /// the mast it is supposed to hang from (#1366).
    fn mast(&self) -> [([f32; 3], f32); 3] {
        let loa = self.loa;
        [
            (
                [0.0, self.heel - loa * 0.007, self.mast_z],
                dim(loa * 0.0107),
            ),
            ([0.0, self.throat, self.mast_z], dim(loa * 0.0086)),
            ([0.0, self.truck, self.mast_z], dim(loa * 0.0057)),
        ]
    }

    /// The mast's radius at height `y`, straight off [`Self::mast`]'s own
    /// stations. Linear between them, which is what an embed depth wants: the
    /// question is how deep to bury a jaw, not where a surface is.
    fn mast_radius_at(&self, y: f32) -> f32 {
        let m = self.mast();
        for w in m.windows(2) {
            let (([_, y0, _], r0), ([_, y1, _], r1)) = (w[0], w[1]);
            if y <= y1 {
                let t = ((y - y0) / (y1 - y0).max(1e-6)).clamp(0.0, 1.0);
                return r0 + (r1 - r0) * t;
            }
        }
        m[2].1
    }

    /// Where a spar that meets the mast at height `y` seats its inboard end:
    /// half a mast radius abaft the mast's axis, at the mast's thickness
    /// THERE. A gaff's jaws embrace the mast and a gooseneck is a fitting on
    /// it; written as a constant offset the gaff cleared the mast at the
    /// nominal size and the boat came apart at the throat (#1366).
    fn jaw(&self, y: f32, rise: f32) -> [f32; 3] {
        [0.0, y + rise, self.mast_z - self.mast_radius_at(y) * 0.5]
    }

    /// The GAFF'S head as a spar head: where [`Self::gaff`] ends the
    /// spar, not where the sail's corner is.
    ///
    /// One definition, read by the spar itself and by anything flown from it.
    /// A second copy of these numbers is exactly how the burgee came to float
    /// clear of the gunter's yard (#1366 defect 4), and a flag at the peak is
    /// the same shape of mistake waiting to happen.
    ///
    /// Only meaningful where [`Rigging::has_gaff_peak`] holds.
    pub(super) fn peak_head(&self) -> Head {
        Head {
            y: self.peak_y + self.loa * 0.009,
            z: self.peak_z,
            r: dim(self.loa * 0.0054),
        }
    }

    /// The masthead as a spar head.
    fn masthead(&self) -> Head {
        Head {
            y: self.truck,
            z: self.mast_z,
            r: self.mast_radius_at(self.truck),
        }
    }

    /// The boom's two ends.
    fn boom_line(&self) -> [([f32; 3], f32); 2] {
        let loa = self.loa;
        [
            (self.jaw(self.gooseneck, -loa * 0.011), dim(loa * 0.0068)),
            (
                [0.0, self.gooseneck + self.boom_rise, self.boom_aft],
                dim(loa * 0.0082),
            ),
        ]
    }

    // --- the parts every rig shares ----------------------------------------

    /// A spar: one timber, its grain along it.
    fn spar(points: &[([f32; 3], f32)], facets: u32, c: &BoatColours) -> Generator {
        let mut m = c.timber.clone();
        m.base_color.0 = m.base_color.0.map(|v| (v * 1.15).min(1.0));
        m.roughness.0 = 0.6;
        let m = Grain::Wood.over(m, 9.0, 90.0);
        prim(sweep(points, facets, 2, m), [0.0; 3], id_quat())
    }

    /// Mast, boom and bowsprit. The bowsprit is slim, and it has a job - it
    /// carries the forestay and the jib's tack.
    fn spars(&self, a: &mut Aloft) {
        let loa = self.loa;
        a.kids.push(Self::spar(&self.mast(), 10, a.c));
        a.kids.push(Self::spar(&self.boom_line(), 8, a.c));
        let [_, stem_y, _] = a.hull.bow_fitting();
        let sprit = [
            ([0.0, stem_y - loa * 0.025, 0.42 * loa], dim(loa * 0.0085)),
            ([0.0, self.tack_y, self.sprit_z], dim(loa * 0.0055)),
        ];
        a.kids.push(Self::spar(&sprit, 8, a.c));
    }

    /// The boom's after end.
    fn boom_end(&self) -> Vec3 {
        Vec3::new(0.0, self.gooseneck + self.boom_rise, self.boom_aft)
    }

    /// The foot of the topping lift and its head.
    pub(super) fn lift(&self, k: f32) -> [Vec3; 2] {
        [
            self.boom_end() + Vec3::Z * 0.020 * k,
            Vec3::new(0.0, self.truck - 0.030 * k, self.mast_z),
        ]
    }

    /// The feet of the shrouds on `side`, and their head.
    pub(super) fn shrouds(hull: &HullProfile, side: f32) -> [Vec3; 3] {
        SHROUDS.map(|zf| Vec3::from(hull.deck_edge(zf, side * 0.985)) + Vec3::Y * 0.004 * hull.loa)
    }

    pub(super) fn hounds(&self) -> Vec3 {
        Vec3::new(0.0, self.hounds, self.mast_z)
    }

    /// Where the shrouds of `side` take hold of the mast.
    pub(super) fn shroud_head(&self, side: f32, k: f32) -> Vec3 {
        self.hounds() + Vec3::X * side * 0.008 * k
    }

    /// The mast itself: where it goes through the deck.
    pub(super) fn step(&self) -> Vec3 {
        Vec3::new(0.0, self.heel, self.mast_z)
    }

    /// The tack and the clew of the mainsail, `(z, y)`.
    fn main_foot(&self, k: f32) -> [[f32; 2]; 2] {
        [
            [self.mast_z - 0.022 * k, self.gooseneck + 0.012 * k],
            [
                self.boom_aft + 0.050 * k,
                self.gooseneck + self.boom_rise + 0.014 * k,
            ],
        ]
    }

    /// A mainsail that is one triangle, its head at `head`.
    fn triangle(&self, a: &mut Aloft, head: [f32; 2]) -> Sail {
        let [tack, clew] = self.main_foot(a.k);
        let corners = Corners {
            tack,
            clew,
            head,
            peak: None,
        };
        let sail = Sail::new(corners, 0.10, SET * a.k, 1.0);
        a.kids.extend(sail.sheets(&a.p.main, 90.0));
        a.work.set(
            &sail.roped(0.0065 * a.k, &[0.20, 0.38]),
            [0.0; 3],
            id_quat(),
        );
        sail
    }

    /// The gaff mainsail, the gaff it hangs from and what hoists the two.
    fn gaff(&self, a: &mut Aloft) -> Sail {
        let (loa, k) = (self.loa, a.k);
        let peak = self.peak_head();
        let throat = self.jaw(self.throat, loa * 0.010);
        let gaff = [(throat, dim(loa * 0.0075)), ([0.0, peak.y, peak.z], peak.r)];
        a.kids.push(Self::spar(&gaff, 8, a.c));
        let [tack, clew] = self.main_foot(k);
        let corners = Corners {
            tack,
            clew,
            head: [self.mast_z - 0.030 * k, self.throat - 0.004 * k],
            peak: Some([peak.z + 0.030 * k, peak.y - 0.030 * k]),
        };
        let sail = Sail::new(corners, 0.10, SET * k, 1.0);
        a.kids.extend(sail.sheets(&a.p.main, 0.0));
        a.work
            .set(&sail.roped(0.0065 * k, &[0.17, 0.33]), [0.0; 3], id_quat());
        // The peak halyard: from a block at the masthead to a band amid the
        // gaff and to its end.
        let block = Vec3::new(0.0, self.truck - 0.050 * k, self.mast_z - 0.028 * k);
        let (from, to) = (Vec3::from(throat), Vec3::new(0.0, peak.y, peak.z));
        let amid = from.lerp(to, 0.62);
        a.work
            .set(&ropework::block(a.p.bright, k), block.to_array(), id_quat())
            .line(stock::HEMP, &[block, amid], 0.0055 * k)
            .line(stock::HEMP, &[block, from.lerp(to, 0.95)], 0.0055 * k)
            .drum(
                stock::IRON,
                [0.019 * k, 0.022 * k],
                amid.to_array(),
                along(to - from),
                0.0,
            );
        self.band(a, self.throat + loa * 0.008, 0.028);
        sail
    }

    /// An iron band round the mast at height `y`.
    fn band(&self, a: &mut Aloft, y: f32, high: f32) {
        let k = a.k;
        a.work.set(
            &ropework::hoop(stock::IRON, self.mast_radius_at(y) + 0.008 * k, high * k),
            [0.0, y, self.mast_z],
            id_quat(),
        );
    }

    /// The jib, its tack at the bowsprit's end and its head at the hounds.
    /// The boat's third identity slot: the one sail small enough to be trim
    /// rather than mass, dyed in the seeded accent (#1365).
    fn jib(&self, a: &mut Aloft) {
        let k = a.k;
        let tack_y = self.tack_y;
        let stay = [self.sprit_end(k), self.hounds()];
        let sail = self.stayed(stay, [0.29 * self.loa, tack_y + 0.130 * k], 0.13, SET * k);
        let cloth = a.c.jib.clone();
        self.headsail(a, &sail, cloth, 1.0, 0.02);
    }

    /// Where the forestay comes down on the bowsprit.
    fn sprit_end(&self, k: f32) -> Vec3 {
        Vec3::new(0.0, self.tack_y, self.sprit_z - 0.012 * k)
    }

    /// Where the bobstay takes hold of the bowsprit.
    pub(super) fn bobstay(&self) -> Vec3 {
        Vec3::new(0.0, self.tack_y, self.sprit_z - self.loa * 0.010)
    }

    /// A triangle of cloth whose luff runs up the stay from `foot` to `head`,
    /// set `x` beside it and bellied that way.
    fn stayed(&self, [foot, head]: [Vec3; 2], clew: [f32; 2], belly: f32, x: f32) -> Sail {
        let on = |t: f32| {
            let at = foot.lerp(head, t);
            [at.z, at.y]
        };
        let corners = Corners {
            tack: on(0.045),
            clew,
            head: on(0.955),
            peak: None,
        };
        Sail::new(corners, belly, x, x.signum())
    }

    /// A headsail set on its stay, and its sheet through a block at `zf` on
    /// the side deck to the cockpit.
    fn headsail(
        &self,
        a: &mut Aloft,
        sail: &Sail,
        cloth: SovereignMaterialSettings,
        side: f32,
        zf: f32,
    ) {
        let (loa, k, hull) = (self.loa, a.k, a.hull);
        a.kids
            .extend(sail.sheets(&cloth, 90.0).into_iter().map(breathing));
        let lead = |zf: f32, up: f32| {
            let z = zf * loa;
            let half = hull.half_beam_at(z);
            Vec3::new(side * half * 0.86, hull.sheer_z(z) + up * k, z)
        };
        let (block, cleat) = (lead(zf, 0.036), lead(-0.10, 0.028));
        a.work
            .set(&sail.roped(0.006 * k, &[]), [0.0; 3], id_quat())
            .line(
                stock::HEMP,
                &[sail.at(0.0, 1.0, 0.0), block, cleat],
                0.005 * k,
            )
            .set(&ropework::block(a.p.bright, k), block.to_array(), id_quat())
            .set(
                &ropework::cleat(k),
                (cleat - Vec3::Y * 0.018 * k).to_array(),
                id_quat(),
            );
    }

    /// Everything that stands and runs: the forestay to the bowsprit's end,
    /// three shrouds a side with their ratlines, the topping lift, the falls
    /// of the halyards at the foot of the mast and the mainsheet. NO backstay:
    /// a gaff peak swings through where one would be.
    fn rope(&self, a: &mut Aloft, main: &Sail) {
        let (loa, k, hull) = (self.loa, a.k, a.hull);
        let (tar, bright) = (a.p.tar, a.p.bright);
        let hounds = self.hounds();
        for side in [-1.0f32, 1.0] {
            let head = self.shroud_head(side, k);
            let feet = Self::shrouds(hull, side);
            let one = ropework::shrouds([tar, bright], &feet, head, 8, k);
            a.work.set(&one, [0.0; 3], id_quat());
        }
        let tip = self.sprit_end(k);
        a.work.line(tar, &[hounds, tip], 0.0065 * k).set(
            &ropework::block(bright, k),
            (tip + Vec3::new(0.0, 0.026, -0.010) * k).to_array(),
            id_quat(),
        );
        a.work.line(stock::HEMP, &self.lift(k), 0.0048 * k);
        // The falls, one to a pin either side of the mast.
        for side in [-1.0f32, 1.0] {
            let pin = Vec3::new(side * 0.030 * k, self.heel + 0.13 * k, self.mast_z);
            let top = Vec3::new(side * 0.008 * k, self.truck - 0.060 * k, self.mast_z);
            a.work.line(stock::HEMP, &[top, pin], 0.0045 * k).set(
                &ropework::hank(bright, k),
                pin.to_array(),
                id_quat(),
            );
        }
        // The mainsheet, from the boom to an iron horse abaft the cockpit.
        let boom = self.boom_end() + Vec3::new(0.0, -0.044, 0.16) * k;
        let z = COCKPIT.0 * loa - 0.045 * k;
        let horse = on_deck(hull, 0.0, z) + Vec3::Y * 0.024 * k;
        a.work
            .set(
                &ropework::tackle(bright, boom, horse, 3, k),
                [0.0; 3],
                id_quat(),
            )
            .block(
                stock::IRON,
                [0.24 * k, 0.012 * k, 0.014 * k],
                (horse - Vec3::Y * 0.016 * k).to_array(),
            );
        self.band(a, self.gooseneck - loa * 0.011, 0.026);
        self.band(a, self.hounds, 0.024);
        // The hoops that hold the luff to the mast.
        let laced = self.luff_top.min(self.truck) - 0.040 * k;
        for up in [0.10f32, 0.22, 0.34, 0.46, 0.58, 0.72, 0.86] {
            let at = main.at(up, 0.0, 0.0);
            if at.y < laced {
                a.work.set(
                    &ropework::hoop(bright, self.mast_radius_at(at.y) + 0.010 * k, 0.010 * k),
                    [0.0, at.y, self.mast_z - 0.004 * k],
                    id_quat(),
                );
            }
        }
    }

    /// The pennant, flying from the highest spar head this rig has: the
    /// highest thing on the boat and one of her identity slots, so it is the
    /// seeded accent, and the one that may glow (#1365).
    fn pennant(&self, a: &mut Aloft, head: Head) {
        let loa = self.loa;
        let at = Vec3::new(0.0, head.y - loa * PENNANT_DROP, head.z - head.r * 0.4);
        a.kids
            .push(flag::pennant(a.p.pennant, at, [loa * 0.110, loa * 0.0186]));
    }
}
