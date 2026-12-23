//! The Pirate kit (#1379): what a sloop carries when her owner's theme is
//! [`mood::BUCCANEER`](crate::seeded_defaults::avatar::mood::BUCCANEER), and
//! nothing any other theme ever draws.
//!
//! # Why this is geometry and not a livery
//!
//! The retired boat catalogue had a "buccaneer kit" of tagged parts, and when
//! it went in #1363 a comment promised the pirate's black colours were "a
//! livery and a rig variant now". They were neither, and they could not be:
//! [`crate::pds::avatar::livery`]'s header is a written decision that nothing
//! there is keyed to the avatar's theme, because hue-keying by theme would
//! put every avatar of a theme in the same boat - and the sail's colour is
//! the scheme's too. The gaff cutter is not hers either; it is equally at
//! home on MARTIAL and WORKING.
//!
//! So the kit is geometry in this type's own builder, gated on the theme the
//! way the longship's serpent is (#1369), and the three colours it needs are
//! fixed ones that ask nothing about the theme.
//!
//! # Why the Pirate and no one else
//!
//! Every other boat theme reaches the sloop plus one to three types of its
//! own; measured over the affinity tables, **Pirate is the only theme in the
//! population whose boat is always the family floor**. Without a kit there is
//! nothing on a Pirate's boat that says Pirate, and four of the first ten
//! Pirate sloop seeds wear the White scheme - a pirate in a white yacht.
//!
//! # What it draws, and what was cut
//!
//! Agreed on the phase-1 renders (`target/dump/vehicles2026-09/pirate/`):
//!
//! | tier     | adds                                         |
//! |----------|----------------------------------------------|
//! | every    | the black ensign and the roger on it         |
//! | Adorned  | gunports, three a side                       |
//! | Battered | the ensign's fly tattered into tongues       |
//!
//! The ensign is on EVERY tier because it is the theme's identity and not an
//! ornament - a Plain pirate is still a pirate.
//!
//! A skull CARVED at the stem head was drawn twice and cut both times. As a
//! modelled head it read at 109 px a metre as a white BALL, which is the
//! ball-on-a-post finial this redesign retired; as a flat bone plaque on the
//! stem cheeks it read as a white smudge low on the bow, nearer to damage
//! than to ornament.

use std::f32::consts::PI;

use bevy::math::{Mat3, Quat, Vec3};

use crate::catalogue::items::steampunk::wrought::P;
use crate::pds::generator::Generator;
use crate::pds::{Fp, Spin, SpinTerm};
use crate::seeded_defaults::{OrnatenessTier, WearTier};

use super::super::super::craftwork::{Coat, Work};
use super::super::profile::HullProfile;
use super::Fit;
use super::hull::{arc, on_deck, outward, skin};
use super::rig::Head;

/// The ensign's fly and drop as fractions of the overall length: 0.30 x 0.20 m
/// on the nominal 3 m boat, which is 33 x 22 px at the play camera's 109 px a
/// metre.
///
/// Agreed on render at that size and DELIBERATELY NOT LARGER: a bigger flag
/// on a 2.8 m boat reads as a cartoon.
const FLY: f32 = 0.098;
const DROP: f32 = 0.065;

/// The taffrail staff, for the two rigs that set no gaff: how far forward of
/// the transom it is stepped, how tall it stands over the deck there and how
/// thick it is - all of the overall length.
const STAFF_STATION: f32 = 0.012;
const STAFF_HEIGHT: f32 = 0.165;
const STAFF_RADIUS: f32 = 0.0055;

/// Where the wind has the ensign: how far aft each fold is as a share of the
/// fly, and how far to the side in shares of it. The middle panel, which
/// carries the roger, is flat.
const FOLDS: [[f32; 2]; 4] = [[0.0, 0.0], [0.22, 0.045], [0.70, -0.030], [1.0, 0.055]];

/// How far and how fast the ensign swings (degrees, s).
const SWING: f32 = 9.0;
const SWING_S: f32 = 2.7;

/// The fly of a BATTERED ensign, `[aft, up]` as shares of its last panel's
/// length and of half the drop: the end that flogs is the end that goes.
const TATTERED: &[P] = &[
    [0.0, -1.0],
    [0.55, -0.88],
    [0.30, -0.52],
    [0.92, -0.26],
    [0.45, 0.02],
    [1.0, 0.36],
    [0.50, 0.60],
    [0.80, 0.97],
    [0.0, 1.0],
];

/// The skull, `[across, up]` in shares of its own half width.
const SKULL: &[P] = &[
    [-0.42, -0.95],
    [0.42, -0.95],
    [0.46, -0.45],
    [0.88, -0.25],
    [1.0, 0.25],
    [0.72, 0.80],
    [0.0, 1.02],
    [-0.72, 0.80],
    [-1.0, 0.25],
    [-0.88, -0.25],
    [-0.46, -0.45],
];
const EYE: &[P] = &[[-0.24, -0.16], [0.20, -0.22], [0.24, 0.14], [-0.14, 0.22]];

/// How far down the section a gunport sits, in radians from the deck edge.
///
/// THE BAND IS BOUNDED BY TWO IDENTITY SLOTS, not by taste: the cove line and
/// the boot top. 0.50 puts the port and its raised lid inside what is left on
/// every hull form at every blueprint corner.
const PORT_THETA: f32 = 0.50;

/// Where the three ports a side stand, as z fractions of the overall length -
/// amidships, where the topsides still face outboard at the chase camera's
/// 22.9 degrees of down-angle.
const PORT_STATIONS: [f32; 3] = [-0.22, -0.09, 0.10];

/// A gunport's side, as a fraction of the overall length: 0.10 m on the
/// nominal boat, 11 px at play distance.
const PORT_SIZE: f32 = 0.033;

/// The lid: how far up the section it is hinged and its own height, as
/// fractions of the port, and how far it has swung open from lying shut.
const LID_HINGE: f32 = 0.56;
const LID_HEIGHT: f32 = 0.50;
const LID_OPEN_DEGREES: f32 = 65.0;

/// Dress a Pirate's sloop, what is made fast in `w`. `peak` is the gaff's
/// head where her rig sets one and `None` where it does not - see
/// [`super::rig::Rigging::has_gaff_peak`].
pub(super) fn dress(kids: &mut Vec<Generator>, w: &mut Work, f: &Fit, peak: Option<Head>) {
    kids.push(ensign(w, f, peak));
    if f.ornateness >= OrnatenessTier::Adorned {
        gunports(w, f);
    }
}

/// The black colours and the roger on them, flown from the gaff's peak or
/// from a staff at the taffrail.
///
/// SEATED half a spar radius inside whatever it flies from, its head on that
/// spar's own CENTRELINE, and the mount is READ - off the gaff spar's own
/// head, or off the deck at the transom - never restated as a fraction, which
/// is how the burgee once came to float clear of a gunter's yard (#1366
/// defect 4).
fn ensign(w: &mut Work, f: &Fit, peak: Option<Head>) -> Generator {
    let loa = f.hull.loa;
    let (fly, drop) = (loa * FLY, loa * DROP);
    let (top, hoist_z) = match peak {
        Some(head) => (head.y, head.z + head.r * 0.5),
        None => {
            let z = f.hull.transom_z() + loa * STAFF_STATION;
            let radius = loa * STAFF_RADIUS;
            let foot = on_deck(f.hull, 0.0, z);
            let head = foot + Vec3::Y * loa * STAFF_HEIGHT;
            w.line(f.p.bright, &[foot - Vec3::Y * 0.010 * loa, head], radius);
            (head.y, z + radius * 0.5)
        }
    };
    let black = Coat::like(&f.c.bunting);
    let bone = Coat::like(&f.c.bone);
    let half = drop / 2.0;
    let mut flag = Work::new();
    let folds = FOLDS.map(|[aft, side]| Vec3::new(side * fly, 0.0, -aft * fly));
    for (i, pair) in folds.windows(2).enumerate() {
        let run = pair[1] - pair[0];
        let way = run.normalize();
        // Across is aft here, so its face looks to port.
        let turn = Quat::from_mat3(&Mat3::from_cols(way, Vec3::Y, way.cross(Vec3::Y)));
        let long = run.length() + 0.002;
        let whole: &[P] = &[[0.0, -1.0], [1.0, -1.0], [1.0, 1.0], [0.0, 1.0]];
        let outline = if i == 2 && f.wear == WearTier::Battered {
            TATTERED
        } else {
            whole
        };
        let mut panel = Work::new();
        let outline: Vec<P> = outline.iter().map(|p| [p[0] * long, p[1] * half]).collect();
        panel.sheet(black, &outline, 0.0);
        if i == 1 {
            let one = roger([black, bone], half * 0.50);
            for (turn, off) in [(0.0, 0.003), (PI, -0.003)] {
                let at = Vec3::new(long / 2.0, half * 0.16, off);
                panel.put(&one, at, Quat::from_rotation_y(turn));
            }
        }
        flag.put(&panel, pair[0], turn);
    }
    let mut part = flag.here();
    part.transform.translation.0 = [0.0, top - half, hoist_z];
    part.spin = Some(Spin {
        terms: vec![SpinTerm::Wobble {
            amplitude: Fp(SWING),
            period: Fp(SWING_S),
        }],
        ..Default::default()
    });
    part
}

/// A skull over crossed bones, `half` across from its middle, facing +Z.
fn roger([black, bone]: [Coat; 2], half: f32) -> Work {
    let sized = |outline: &[P], x: f32, y: f32| -> Vec<P> {
        outline
            .iter()
            .map(|p| [(p[0] + x) * half, (p[1] + y) * half])
            .collect()
    };
    let mut w = Work::new();
    w.sheet(bone, &sized(SKULL, 0.0, 0.0), 0.0);
    for x in [-0.42f32, 0.42] {
        w.sheet(black, &sized(EYE, x, 0.06), 0.002);
    }
    let bar: &[P] = &[[-1.45, -0.14], [1.45, -0.14], [1.45, 0.14], [-1.45, 0.14]];
    for lay in [1.0f32, -1.0] {
        let mut one = Work::new();
        one.sheet(bone, &sized(bar, 0.0, 0.0), 0.0);
        for x in [-1.42f32, 1.42] {
            let knob: &[P] = &[[-0.16, 0.0], [0.0, -0.32], [0.16, 0.0], [0.0, 0.32]];
            one.sheet(bone, &sized(knob, x, 0.0), 0.0);
        }
        w.put(
            &one,
            Vec3::new(0.0, -half, -0.001),
            Quat::from_rotation_z(lay * 0.42),
        );
    }
    w
}

/// Three gunports a side: a dark panel let into the topsides with its lid
/// hinged UP and standing open over it.
///
/// PIERCED WITHOUT A HOLE, because there is no alpha to cut one with (#1359
/// rule 4): the dark of an open port is a panel, and the lid over it is what
/// says the darkness is a port rather than a stain.
fn gunports(w: &mut Work, f: &Fit) {
    let (hull, k) = (f.hull, f.k);
    let port = hull.loa * PORT_SIZE;
    let dark = Coat::like(&f.c.port);
    for side in [1.0f32, -1.0] {
        for zf in PORT_STATIONS {
            let z = zf * hull.loa;
            w.block_turned(
                dark,
                [port, port, 0.014 * k],
                skin(hull, z, PORT_THETA, side).to_array(),
                facing(hull, z, PORT_THETA, side, 0.0),
            );
            // The lid, HINGED ON THE SKIN at the port's top edge and swung up
            // and out from there, its hinge edge let into the planking.
            let theta = PORT_THETA - arc(hull, z, port * LID_HINGE);
            let turn = facing(hull, z, theta, side, LID_OPEN_DEGREES);
            let high = port * LID_HEIGHT;
            let hang = Quat::from_array(turn.0) * Vec3::NEG_Y;
            w.block_turned(
                f.p.bright,
                [port * 1.06, high, 0.012 * k],
                (skin(hull, z, theta, side) + hang * high * 0.44).to_array(),
                turn,
            );
        }
    }
}

/// The turn that shows a panel's Z along the skin's normal there, swung open
/// about its top edge by `open` degrees.
fn facing(hull: &HullProfile, z: f32, theta: f32, side: f32, open: f32) -> crate::pds::Fp4 {
    let out = outward(hull, z, theta, side);
    let up = (Vec3::Y - out * out.y).normalize_or(Vec3::Y);
    let turn = Quat::from_mat3(&Mat3::from_cols(up.cross(out), up, out))
        * Quat::from_rotation_x(-open.to_radians());
    super::super::super::craftwork::fp4(turn)
}
