//! The sloop's hull and her decks - everything of her that is swept, and all
//! of it read off the [`HullProfile`].
//!
//! The hull is laid in courses ([`course`]): the painted sheer strake, two
//! more strakes with their laps, the boot top and the bottom paint, each a
//! shell a little prouder than the one above it. So the lines along her
//! follow her exactly, at one draw each for both sides.

use bevy::math::Vec3;

use crate::pds::generator::{Generator, UvMapping};
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::types::Fp3;

use super::super::super::common::{id_quat, prim, spine, with_cut};
use super::super::super::craftwork::{
    Coat, Grain, Work,
    planked::{SAMPLES, Skin, course},
    thrown,
};
use super::super::profile::HullProfile;
use super::super::{BoatColours, dim};

/// Where each course of the hull begins, in turns under the deck edge (0.25
/// is the keel), and how proud of the hull's own size it stands.
///
/// The boot top is placed so that it lands ON the waterline amidships and
/// creeps a little above it at the quarters, which is what a boot top does.
/// The SHEER STRAKE is the boot top's own colour close under the rail, and it
/// is there because of where the chase camera stands (#1365): from 22.9
/// degrees up the topsides roll away under the deck edge, so the boot top is
/// the one line a player almost never sees.
const SHEER: [f32; 2] = [0.0, 1.0];
const STRAKE: [f32; 2] = [0.021, 1.012];
const LOW_STRAKE: [f32; 2] = [0.074, 1.024];
const BOOT: [f32; 2] = [0.110, 1.034];
const BOTTOM: [f32; 2] = [0.123, 1.042];

/// Deck camber and side-deck crown, as section-depth factors on their own
/// sweeps: the after deck is flatter, for what is stowed on it.
const DECK_CROWN: f32 = 0.14;
const AFTER_CROWN: f32 = 0.085;
const SIDE_DECK_CROWN: f32 = 0.26;

/// The laid deck's radius as a fraction of the hull's at the same station -
/// just inside the sheer, so the deck edge meets the rub rail rather than
/// overhanging it.
pub(super) const DECK_INSET: f32 = 0.985;

/// Half the width of a side deck, as a fraction of the half beam.
pub(super) const SIDE_DECK: f32 = 0.18;

/// The laid deck is set down into the hull by the LESSER of these two: a
/// fraction of the freeboard, and a fraction of the deck's own crown at that
/// station - at both ends, where the beam goes to nothing, a constant drop
/// shows the hull's cut face over the deck (#1366 defect 3).
const DECK_DROP: f32 = 0.04;
const DECK_DROP_OF_CROWN: f32 = 0.25;

/// The cockpit's ends, as z fractions of the overall length. The deck is
/// broken here rather than drawn over: a sweep cannot be holed, so a sunk sole
/// under an unbroken deck is simply invisible.
pub(super) const COCKPIT: (f32, f32) = (-0.421, -0.121);

/// How far ahead of the cockpit the fore deck begins, over the overall
/// length: the companionway stands in the gap.
pub(super) const OPEN: f32 = 0.085;

/// The height of the laid deck's EDGE at `z` (m). Everything that stands ON
/// the deck reads it, so a fitting cannot be seated on a deck that is not
/// there.
pub(super) fn deck_y(hull: &HullProfile, z: f32) -> f32 {
    let crown = DECK_CROWN * DECK_INSET * hull.half_beam_at(z);
    hull.sheer_z(z) - (hull.freeboard * DECK_DROP).min(crown * DECK_DROP_OF_CROWN)
}

/// The stations of a sweep, each with its radius there (m).
type Stations = Vec<([f32; 3], f32)>;

/// The stations of a laid deck from `from` to `to`: its edge and its half
/// width, under the crown it is laid with.
fn deck_run(hull: &HullProfile, from: f32, to: f32) -> Stations {
    super::super::shape::run_z(hull, from, to)
        .iter()
        .map(|&z| ([0.0, deck_y(hull, z), z], hull.half_beam_at(z) * DECK_INSET))
        .collect()
}

/// The two laid decks, fore and after, each with its crown.
fn decks(hull: &HullProfile) -> [(Stations, f32); 2] {
    let loa = hull.loa;
    [
        (
            deck_run(hull, (COCKPIT.1 + OPEN) * loa, hull.stem_z()),
            DECK_CROWN,
        ),
        (
            deck_run(hull, hull.transom_z(), COCKPIT.0 * loa),
            AFTER_CROWN,
        ),
    ]
}

/// The point over `x` at the station `z` of the laid deck as it is drawn: the
/// after deck abaft the middle of the cockpit, the fore deck before it.
pub(super) fn on_deck(hull: &HullProfile, x: f32, z: f32) -> Vec3 {
    let [fore, after] = decks(hull);
    let abaft = z < (COCKPIT.0 + COCKPIT.1) / 2.0 * hull.loa;
    let (run, crown) = if abaft { after } else { fore };
    Vec3::new(x, Skin::new(&run, crown).over(x, z), z)
}

/// A point on the topsides as drawn, `theta` radians down from the deck edge
/// at station `z` on `side`.
pub(super) fn skin(hull: &HullProfile, z: f32, theta: f32, side: f32) -> Vec3 {
    let turns = theta / std::f32::consts::TAU;
    let proud = [LOW_STRAKE, STRAKE, SHEER]
        .into_iter()
        .find(|[from, _]| turns >= *from)
        .map_or(1.0, |[_, proud]| proud);
    Skin::new(&stations(hull), hull.section).at(z, theta, side, proud)
}

/// How many radians of the section `metres` of arc spans at station `z`.
pub(super) fn arc(hull: &HullProfile, z: f32, metres: f32) -> f32 {
    metres / (hull.half_beam_at(z) * hull.section).max(1e-4)
}

/// The way the skin looks there, by difference along both of its own
/// directions: the hull tapers along her length as well as round her section,
/// so it leans forward as well as outward.
pub(super) fn outward(hull: &HullProfile, z: f32, theta: f32, side: f32) -> Vec3 {
    let at = skin(hull, z, theta, side);
    let round = skin(hull, z, theta + 1e-3, side) - at;
    let along = skin(hull, z + hull.loa * 1e-3, theta, side) - at;
    let n = round.cross(along).normalize_or(Vec3::X * side);
    n * (n.x * side).signum()
}

/// A swept shape whose section is squashed by its own node scale - a deck, a
/// foil. **The path is pre-divided by that scale here**, for a node scale
/// moves its path as well as its profile: callers pass TRUE metres and get
/// true metres.
///
/// `cut` is the swept profile's kept fraction: `[0.5, 1.0]` is the lower half,
/// `[0.0, 0.5]` the upper half (a crown), `[0.0, 1.0]` the whole tube.
pub(super) fn sweep(
    points: &[([f32; 3], f32)],
    resolution: u32,
    samples: u32,
    scale: [f32; 3],
    cut: [f32; 2],
    material: SovereignMaterialSettings,
) -> Generator {
    let path: Vec<([f32; 3], f32)> = points
        .iter()
        .map(|&([x, y, z], r)| ([x / scale[0], y / scale[1], z / scale[2]], dim(r)))
        .collect();
    let mut node = prim(
        with_cut(
            super::super::super::common::sweep(&path, resolution, samples, material),
            cut,
            [0.0, 1.0],
            0.0,
        ),
        [0.0; 3],
        id_quat(),
    );
    node.transform.scale = Fp3(scale);
    node
}

/// A plain spine - a rail, a post - in the root frame.
pub(super) fn line(
    points: &[([f32; 3], f32)],
    resolution: u32,
    material: SovereignMaterialSettings,
) -> Generator {
    prim(spine(points, resolution, material), [0.0; 3], id_quat())
}

/// The hull's stations as a sweep path.
fn stations(hull: &HullProfile) -> Stations {
    hull.stations()
        .iter()
        .map(|s| ([0.0, s.sheer, s.z], s.half_beam))
        .collect()
}

/// Topsides, their painted lines, the bottom and the rub rails.
pub(super) fn shell(kids: &mut Vec<Generator>, hull: &HullProfile, c: &BoatColours) {
    let st = stations(hull);
    let laid = |[from, proud]: [f32; 2], facets: u32, m: &SovereignMaterialSettings| {
        course(&st, hull.section, proud, from, facets, m.clone())
    };
    let planks = |shade: f32| {
        let mut m = c.topsides.clone();
        m.base_color = Fp3(m.base_color.0.map(|v| v * shade));
        if c.varnished {
            Grain::Boards.over(m, 16.0, 0.0)
        } else {
            m
        }
    };
    kids.push(laid(SHEER, 18, &c.boot));
    for part in [
        laid(STRAKE, 18, &planks(1.0)),
        laid(LOW_STRAKE, 16, &planks(0.90)),
    ] {
        kids.push(thrown(part, UvMapping::PlanarX));
    }
    kids.push(laid(BOOT, 14, &c.boot));
    kids.push(laid(BOTTOM, 14, &c.antifoul));
    transom(kids, hull, c);
    kids.push(rub_rail(hull, c));
}

/// The rub rail on the deck edge, once round her from quarter to quarter: the
/// line that gives a hull her sheer at play distance.
///
/// A sweep takes sixteen stations, so each side has seven of the hull's ten:
/// those between which the curve stays within a third of the rail's own
/// thickness of the deck edge, on every plan form.
fn rub_rail(hull: &HullProfile, c: &BoatColours) -> Generator {
    let kept: [usize; 7] = if has_transom(hull) {
        [0, 1, 3, 5, 6, 7, 8]
    } else {
        [0, 2, 3, 4, 6, 7, 8]
    };
    let st = hull.stations();
    let r = dim(hull.loa * 0.0085);
    let at = |side: f32, x: f32, i: usize| {
        let ahead = if i == st.len() - 1 { r * 0.5 } else { 0.0 };
        (
            [side * x, st[i].sheer + hull.loa * 0.002, st[i].z + ahead],
            r,
        )
    };
    let mut run: Vec<([f32; 3], f32)> =
        kept.iter().map(|&i| at(-1.0, st[i].half_beam, i)).collect();
    let stem = st.len() - 1;
    run.extend([-1.0f32, 1.0].map(|side| at(side, r * 0.35, stem)));
    run.extend(kept.iter().rev().map(|&i| at(1.0, st[i].half_beam, i)));
    sweep(&run, 6, 5, [1.0; 3], [0.0, 1.0], c.brightwork.clone())
}

/// How far the board across a hull's stern reaches past her planking.
const TRANSOM_OVER: f32 = 1.058;

/// Whether she has a transom at all: a canoe stern closes on a post.
pub(super) fn has_transom(hull: &HullProfile) -> bool {
    hull.stations()[0].half_beam > hull.half_beam * 0.3
}

/// How far abaft the ends of her courses the transom's after face stands.
const TRANSOM_OUT: f32 = 0.005;

/// The point `x` to the side and `y` up on the transom's after face, and the
/// way that face looks: it rakes with her sheer.
pub(super) fn on_transom(hull: &HullProfile, x: f32, y: f32) -> (Vec3, Vec3) {
    Skin::new(&stations(hull), hull.section).across_stern(x, y, -hull.loa * TRANSOM_OUT)
}

/// The transom: one varnished board across the ends of all her courses.
fn transom(kids: &mut Vec<Generator>, hull: &HullProfile, c: &BoatColours) {
    if !has_transom(hull) {
        return;
    }
    let r = hull.stations()[0].half_beam * TRANSOM_OVER;
    let skin = Skin::new(&stations(hull), hull.section);
    let board = sweep(
        &[-TRANSOM_OUT, 0.006].map(|d| (skin.stern(d * hull.loa), r)),
        18,
        2,
        [1.0, hull.section, 1.0],
        [0.5, 1.0],
        Grain::Wood.over(c.brightwork.clone(), 14.0, 0.0),
    );
    kids.push(thrown(board, UvMapping::PlanarZ));
}

/// Keel fin, its lead and the rudder. On show, because she hovers: a
/// boat's underbody is normally the half nobody sees, and this one spends its
/// whole life a quarter of a draft above the ground.
pub(super) fn underbody(kids: &mut Vec<Generator>, hull: &HullProfile, c: &BoatColours) {
    let (loa, draft) = (hull.loa, hull.draft);
    // The fin's top follows the canoe bottom read off the profile and its
    // bottom is the design draft, so it is deepest FORWARD, where the canoe is
    // shallowest - which is what a constant draft line means.
    let fin: Vec<([f32; 3], f32)> = [
        (0.1857, -0.464),
        (0.1071, -0.929),
        (0.0179, -1.000),
        (-0.0893, -0.964),
        (-0.1571, -0.679),
    ]
    .iter()
    .map(|&(zf, bf)| {
        let z = zf * loa;
        let top = hull.keel_at(z) + loa * 0.0043;
        let bottom = bf * draft;
        (
            [0.0, (top + bottom) * 0.5, z],
            dim((top - bottom) * 0.5).max(0.02),
        )
    })
    .collect();
    kids.push(sweep(
        &fin,
        10,
        4,
        [0.16, 1.0, 1.0],
        [0.0, 1.0],
        c.antifoul.clone(),
    ));
    // The lead along its foot: the fin's own sweep a hair larger, cut to a
    // band about its lowest edge. Without it the fin is the same antifoul red
    // as the hull it grows out of and does not read as a keel at all.
    let lead: Vec<([f32; 3], f32)> = fin.iter().map(|&(p, r)| (p, r * 1.03)).collect();
    kids.push(sweep(
        &lead,
        8,
        4,
        [0.20, 1.0, 1.0],
        [0.64, 0.86],
        c.lead.clone(),
    ));
    // The rudder, hung on the profile's own after end, so a canoe stern
    // carries it on her sternpost without being told she has one.
    let [_, head, transom] = hull.stern_fitting();
    let rudder = [
        ([0.0, head - loa * 0.018, transom], dim(loa * 0.0179)),
        (
            [0.0, draft * 0.143, transom - loa * 0.011],
            dim(loa * 0.0279),
        ),
        (
            [0.0, -draft * 0.893, transom - loa * 0.021],
            dim(loa * 0.0161),
        ),
    ];
    kids.push(sweep(
        &rudder,
        10,
        4,
        [0.17, 1.0, 1.0],
        [0.0, 1.0],
        c.antifoul.clone(),
    ));
}

/// The material of a laid deck.
fn boards(c: &BoatColours) -> SovereignMaterialSettings {
    let mut m = c.timber.clone();
    m.base_color = Fp3(m.base_color.0.map(|v| (v * 1.2).min(1.0)));
    Grain::Boards.over(m, 13.0, 90.0)
}

/// The laid decks: one before the companionway, one abaft the cockpit and one
/// down each side of it.
pub(super) fn deck(kids: &mut Vec<Generator>, hull: &HullProfile, c: &BoatColours) {
    let boards = boards(c);
    let loa = hull.loa;
    let fore = (COCKPIT.1 + OPEN) * loa;
    for (run, crown) in decks(hull) {
        let deck = sweep(
            &run,
            12,
            SAMPLES,
            [1.0, crown, 1.0],
            [0.0, 0.5],
            boards.clone(),
        );
        kids.push(thrown(deck, UvMapping::PlanarY));
    }
    // The side decks are one run round the cockpit, from the companionway aft,
    // under the after deck and forward again. It dives where it passes under
    // the other two, or they would lie in one another's surface.
    let side_r = hull.half_beam * SIDE_DECK;
    let (lap, dive) = (loa * 0.012, loa * 0.0075);
    let side = |side: f32| {
        [
            (fore + lap, dive),
            (fore, 0.0),
            (COCKPIT.1 * loa, 0.0),
            (-0.236 * loa, 0.0),
            (-0.339 * loa, 0.0),
            (COCKPIT.0 * loa, 0.0),
            (COCKPIT.0 * loa - loa * 0.010, dive),
        ]
        .map(|(z, under)| {
            // It draws in as it turns, or its bend would swing out through
            // the planking.
            let r = match z / loa {
                at if at < COCKPIT.0 - 0.005 => 0.80,
                at if at < COCKPIT.0 + 0.005 => 0.94,
                _ => 1.0,
            };
            let x = hull.half_beam_at(z) * DECK_INSET - side_r * (2.0 - r);
            ([side * x, deck_y(hull, z) - under, z], side_r * r)
        })
    };
    let mut run: Vec<([f32; 3], f32)> = side(-1.0).to_vec();
    let under = COCKPIT.0 * loa - lap * 2.5;
    run.push((
        [0.0, deck_y(hull, under) - dive * 3.0, under],
        side_r * 0.35,
    ));
    run.extend(side(1.0).into_iter().rev());
    let ring = sweep(&run, 8, 3, [1.0, SIDE_DECK_CROWN, 1.0], [0.0, 1.0], boards);
    kids.push(thrown(ring, UvMapping::PlanarY));
}

/// The toe rail just inboard of the deck edge, standing proud of the deck.
pub(super) fn toe_rail(w: &mut Work, hull: &HullProfile, coat: Coat, k: f32) {
    let inset = hull.half_beam * 0.10;
    for side in [-1.0f32, 1.0] {
        let run: Vec<Vec3> = hull
            .stations()
            .iter()
            .filter(|s| s.half_beam >= inset * 2.0)
            .map(|s| Vec3::new(side * (s.half_beam - inset), s.sheer + 0.014 * k, s.z))
            .collect();
        for pair in run.windows(2) {
            w.strip(
                coat,
                [pair[0], pair[1]],
                [0.034 * k, 0.012 * k],
                Vec3::X * side,
            );
        }
    }
}
