//! The scow's flat-bottomed hull and what every scow carries on it - all of
//! it read off the [`HullProfile`] and the ONE polygon her section is swept
//! as.
//!
//! # The section is a trapezoid, on purpose
//!
//! A Spine's `resolution` counts segments over the KEPT arc
//! (`world_builder/prim/sweeps.rs`), so the lower half-pipe swept at
//! [`HULL_RES`] = 3 has exactly four vertices round its section: the deck
//! edge, a chine 60 degrees round, the other chine, the other deck edge. That
//! is a FLAT BOTTOM half the deck's width under flared sides - a punt - and
//! the `path_cut` caps at her ends are trapezoid transom faces.
//!
//! The polygon's bottom lies at `cos 30` of the swept radius, not at the
//! radius. So the profile keeps `section` as her DEPTH per half-beam - the
//! keel it derives, `sheer - half_beam x section`, is the drawn flat bottom
//! and every read off it is exact - and the node is y-scaled by
//! [`node_section`], which is `section / cos 30`.

use std::f32::consts::PI;

use bevy::math::Vec3;

use crate::pds::generator::{Generator, UvMapping};

use super::super::super::craftwork::{
    Coat, Grain, Work, along, coarse, device, faced, planked::Skin, stock, thrown,
};
use super::super::ScowColours;
use super::super::profile::HullProfile;
use super::super::shape::{DECK_CROWN, UPRIGHT, deck_run, hull_path, line, panel, run_z, sweep};
use super::{Fit, hold_z};

/// Segments over the hull's kept half-section - see the module docs.
const HULL_RES: u32 = 3;

/// How far down the res-3 polygon reaches per unit of its swept radius:
/// `cos 30`, the flat between the two chines.
const BOTTOM: f32 = 0.866_025_4;

/// The shell is BORED, so the hold is a real well the cargo stands in - a
/// solid sweep's cut face is a flat lid at the sheer. The wall is a tenth of
/// the half-beam.
pub(super) const HOLLOW: f32 = 0.90;

/// The hold floor's depth under the sheer, over the bored shell's inner
/// depth: most of the way down, so the cargo stands IN the hold.
const FLOOR: f32 = 0.55;

/// The hull node's y-scale: her section depth over the polygon's reach.
fn node_section(hull: &HullProfile) -> f32 {
    hull.section / BOTTOM
}

/// The top of a crowned deck run (a [`deck_run`]: radius 0.985 of the
/// half-beam, crown [`DECK_CROWN`]) at `z`, `x` off the centreline.
pub(super) fn deck_y(hull: &HullProfile, z: f32, x: f32) -> f32 {
    let r = hull.half_beam_at(z) * 0.985;
    hull.sheer_z(z) - hull.loa * 0.002 + r * DECK_CROWN * (1.0 - (x / r).powi(2)).max(0.0).sqrt()
}

/// How deep under the sheer the hold floor lies amidships.
pub(super) fn floor_depth(hull: &HullProfile) -> f32 {
    hull.half_beam_at(0.0) * hull.section * HOLLOW * FLOOR
}

/// Half-width of the bored shell's INNER face `depth` under the sheer at `z`:
/// down the flared side from the deck edge to the chine, then the flat
/// bottom's half-width.
pub(super) fn inner_half_width(hull: &HullProfile, z: f32, depth: f32) -> f32 {
    let hb = hull.half_beam_at(z) * HOLLOW;
    let chine = hb * hull.section;
    if depth <= chine {
        hb + (hb * 0.5 - hb) * depth / chine
    } else {
        hb * 0.5
    }
}

/// A point on the flared topsides at `z`, `f` of the way down from the deck
/// edge to the chine on `side`, and the way the side looks there.
pub(super) fn side_point(hull: &HullProfile, z: f32, f: f32, side: f32) -> (Vec3, Vec3) {
    planks(hull).flank(z, f, side)
}

/// Her planking as it is drawn.
fn planks(hull: &HullProfile) -> Skin {
    Skin::new(&hull_path(hull, 1.0, 0.0, None), node_section(hull))
}

/// The structural root. `apply_travel_pose` OVERWRITES the root's
/// translation, so whatever the root is sits at the waterline centre - which
/// on a bored hull is the void under the hold floor. So the root is a SPINE,
/// whose points are its own: a keelson post from the shell's inner bottom up
/// to the floor, honestly touching both.
pub(super) fn root(hull: &HullProfile, c: &ScowColours) -> Generator {
    let l = hull.loa;
    let (za, zf) = hold_z(hull);
    let zm = (za + zf) * 0.5;
    let floor = hull.sheer_z(zm) - floor_depth(hull);
    let bottom = hull.sheer_z(zm) - hull.half_beam_at(zm) * hull.section * HOLLOW;
    line(
        &[
            ([0.0, bottom - l * 0.006, zm], l * 0.02),
            ([0.0, floor, zm], l * 0.02),
        ],
        6,
        &c.interior,
    )
}

/// The bored shell in its planks, a solid plug at each end whose cap IS that
/// end's transom face, and the gunwale rail on the deck edge. No bright line down her topsides: at the chase camera's 22.9
/// degrees they roll away under the deck edge (#1365), so her identity line
/// is on the deckhouse roof.
pub(super) fn skin(kids: &mut Vec<Generator>, hull: &HullProfile, c: &ScowColours) {
    let l = hull.loa;
    let sc = [1.0, node_section(hull), 1.0];
    let st = hull.stations();
    let path: Vec<_> = st
        .iter()
        .map(|s| ([0.0, s.sheer, s.z], s.half_beam))
        .collect();
    let laid = Grain::Boards.over(c.hull.clone(), 13.0, 0.0);
    let shell = sweep(&path, HULL_RES, sc, [0.5, 1.0], &laid, HOLLOW);
    kids.push(thrown(shell, UvMapping::PlanarX));
    let (t, b) = (hull.transom_z(), hull.stem_z());
    for (z0, z1) in [(t - 0.003, t + l * 0.03), (b - l * 0.03, b + 0.003)] {
        let plug = [
            (
                [0.0, hull.sheer_z(z0), z0],
                hull.half_beam_at(z0.clamp(t, b)) * 0.998,
            ),
            (
                [0.0, hull.sheer_z(z1), z1],
                hull.half_beam_at(z1.clamp(t, b)) * 0.998,
            ),
        ];
        kids.push(sweep(&plug, HULL_RES, sc, [0.5, 1.0], &c.transom, 0.0));
    }
    for side in [-1.0f32, 1.0] {
        let pts: Vec<_> = st
            .iter()
            .map(|s| ([side * s.half_beam * 0.995, s.sheer, s.z], l * 0.0080))
            .collect();
        kids.push(coarse(line(&pts, 8, &c.rail), 3));
    }
}

/// The rubbing strake under the gunwale and a log along the chine, where the
/// flared side turns into her flat bottom: drawn, for they take the pot that
/// her other timbers are painted from.
pub(super) fn wales(w: &mut Work, hull: &HullProfile, coat: Coat) {
    let l = hull.loa;
    for side in [-1.0f32, 1.0] {
        for (down, r) in [(0.30f32, 0.0068f32), (0.985, 0.0060)] {
            let pts: Vec<_> = hull
                .stations()
                .iter()
                .map(|s| side_point(hull, s.z, down, side).0)
                .collect();
            w.line(coat, &pts, l * r);
        }
    }
}

/// The hold's ribs down both sides, and the coamings at its two ends.
pub(super) fn ribs(w: &mut Work, f: &Fit, floor_y: f32) {
    let (hull, k) = (f.hull, f.k);
    let (za, zf) = hold_z(hull);
    for i in 0..7 {
        let z = za + (zf - za) * (i as f32 + 0.5) / 7.0;
        let sh = hull.sheer_z(z);
        for side in [-1.0f32, 1.0] {
            let at = |y: f32| Vec3::new(side * inner_half_width(hull, z, sh - y), y, z);
            let ends = [at(sh - 0.004 * k), at(floor_y)];
            w.strip(
                f.p.wood,
                ends,
                [0.030 * k, 0.022 * k],
                Vec3::new(-side, 0.4, 0.0),
            );
        }
    }
    // The coamings follow the ends of the two decks as they are drawn: the
    // rings of a deck laid up a rise lean, so each ends in an arc.
    let l = hull.loa;
    for (run, end) in [
        (run_z(hull, hull.transom_z() + l * 0.004, za), 1.0f32),
        (run_z(hull, zf, hull.stem_z() - l * 0.004), -1.0),
    ] {
        let path: Vec<([f32; 3], f32)> = run
            .into_iter()
            .map(|z| {
                (
                    [0.0, hull.sheer_z(z) - l * 0.002, z],
                    hull.half_beam_at(z) * 0.985,
                )
            })
            .collect();
        let deck = Skin::new(&path, DECK_CROWN);
        let lip: Vec<Vec3> = (0..=10)
            .map(|i| {
                let round = 0.10 + (PI - 0.20) * i as f32 / 10.0;
                deck.at(end * 1.0e3, -round, 1.0, 1.0) + Vec3::Y * 0.004 * k
            })
            .collect();
        for pair in lip.windows(2) {
            let over = (pair[1] - pair[0]) * 0.04;
            let ends = [pair[0] - over, pair[1] + over];
            w.strip(f.p.post, ends, [0.044 * k, 0.026 * k], Vec3::Z);
        }
    }
}

/// The painted board across her stern: a frame, the figure of her mood in the
/// middle and a row of lozenges to either side, as the boat people paint
/// theirs.
pub(super) fn stern_board(w: &mut Work, f: &Fit) {
    let (hull, k) = (f.hull, f.k);
    let t = hull.transom_z();
    let (hb, sh) = (hull.half_beam_at(t), hull.sheer_z(t));
    let deep = hb * hull.section;
    // The punt's end is raked, so all of it is laid in the plane of that end.
    let skin = planks(hull);
    let high = deep * 0.56;
    let y = sh - deep * 0.40;
    let half = hb * (1.0 - 0.5 * 0.70) * 0.98;
    let (_, out) = skin.across_stern(0.0, y, 0.0);
    let up = (Vec3::Y - out * out.y).normalize();
    let turn = faced(up, out);
    // The point `x` across and `v` up her stern from the board's middle.
    let middle = skin.across_stern(0.0, y, 0.0).0 + out * 0.004;
    let right = up.cross(out);
    let at =
        |x: f32, v: f32, proud: f32| (middle + right * x + up * v + out * proud * k).to_array();
    let slab = |w: &mut Work, coat: Coat, half: f32, high: f32, proud: f32| {
        w.block_turned(
            coat,
            [2.0 * half, high, 0.012 * k],
            at(0.0, 0.0, proud),
            turn,
        );
    };
    slab(w, f.p.board, half, high, 0.002);
    slab(w, f.p.blade, half - 0.012 * k, high - 0.024 * k, 0.006);
    let r = high * 0.40;
    w.drum(
        f.p.board,
        [r * 1.12, 0.012 * k],
        at(0.0, 0.0, 0.009),
        along(out),
        0.0,
    );
    let ink = device::worn(
        f.kind.mood,
        f.p.blade.clear_of(f.p.board, stock::SHADE),
        f.p.board,
    );
    let figure = device::figure(f.kind.mood, ink, r * 0.92);
    w.set(&figure, at(0.0, 0.0, 0.017), turn);
    let gem = [[0.0, -1.0], [0.62, 0.0], [0.0, 1.0], [-0.62, 0.0]];
    let step = high * 0.52;
    let n = (((half - r * 1.3) / step) as usize).max(1);
    for i in 0..n {
        for side in [-1.0f32, 1.0] {
            let x = side * (r * 1.12 + step * (i as f32 + 0.62));
            for (by, coat, proud) in [(0.34f32, f.p.board, 0.0150f32), (0.17, ink, 0.0175)] {
                let outline: Vec<[f32; 2]> = gem.iter().map(|p| p.map(|v| v * high * by)).collect();
                w.sheet_turned(coat, &outline, at(x, 0.0, proud), turn);
            }
        }
    }
}

/// The crowned foredeck from the hold to the stem and the after deck from
/// the transom to the hold - the hold is the gap between them.
pub(super) fn decks(kids: &mut Vec<Generator>, hull: &HullProfile, c: &ScowColours) {
    let l = hull.loa;
    let (za, zf) = hold_z(hull);
    kids.push(deck_run(hull, zf, hull.stem_z() - l * 0.004, &c.deck, 0.0));
    kids.push(deck_run(
        hull,
        hull.transom_z() + l * 0.004,
        za,
        &c.deck,
        0.0,
    ));
}

/// The hold floor inside the bored shell, let into the wall at both sides.
/// Returns its top.
pub(super) fn hold_floor(kids: &mut Vec<Generator>, hull: &HullProfile, c: &ScowColours) -> f32 {
    let l = hull.loa;
    let (za, zf) = hold_z(hull);
    let depth = floor_depth(hull);
    let zm = (za + zf) * 0.5;
    let y = hull.sheer_z(zm) - depth;
    let wall = hull.half_beam * (1.0 - HOLLOW);
    let w = inner_half_width(hull, za, depth).min(inner_half_width(hull, zf, depth));
    kids.push(panel(
        [2.0 * (w + wall * 0.5), l * 0.012, (zf - za) + l * 0.04],
        &c.floor,
        [0.0, y - l * 0.006, zm],
        UPRIGHT,
        0.0,
    ));
    y
}

/// The painted board across her blunt bow: chevrons in a frame, the way a
/// barge shows her nose to whoever comes the other way.
pub(super) fn bow_board(w: &mut Work, f: &Fit) {
    let (hull, k) = (f.hull, f.k);
    // The corners of the end her planking is drawn with: deck edge and chine.
    let skin = planks(hull);
    let edge = |theta: f32| skin.at(1.0e3, theta, 1.0, 1.0);
    let (top, low) = (edge(0.0), edge(PI / 3.0));
    let half = top.lerp(low, 0.70).x * 0.97;
    let [top, low] = [top, low].map(|p| Vec3::new(0.0, p.y, p.z));
    let up = (top - low).normalize_or(Vec3::Y);
    let out = Vec3::X.cross(up);
    let high = (top - low).length() * 0.54;
    let turn = faced(up, out);
    let middle = top.lerp(low, 0.42) + out * 0.003;
    let at = |proud: f32| (middle + out * proud * k).to_array();
    let border = 0.012 * k;
    let field = [half - border, high / 2.0 - border];
    for (coat, [wide, tall], proud) in [
        (f.p.board, [half, high / 2.0], 0.000f32),
        (f.p.blade, field, 0.004),
    ] {
        w.block_turned(coat, [2.0 * wide, 2.0 * tall, 0.016 * k], at(proud), turn);
    }
    // Five stripes a side, and every other one left in the field's colour.
    let [wide, tall] = field;
    let lean = tall * 1.1;
    let s = (wide - lean) / 5.0;
    if s < 0.004 {
        return;
    }
    for i in [0.0f32, 2.0, 4.0] {
        let x = i * s;
        let stripe = [
            [x, -tall],
            [x + s, -tall],
            [x + s + lean, tall],
            [x + lean, tall],
        ];
        let mut other = stripe.map(|[x, y]| [-x, y]);
        other.reverse();
        for outline in [stripe, other] {
            w.sheet_turned(f.p.board, &outline, at(0.0145), turn);
        }
    }
}
