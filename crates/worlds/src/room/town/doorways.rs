//! The trodden ways to the doors of the houses one walks into (#2174). Most
//! houses of a place are shut; the one that is open is the one people go to,
//! so the grass before it is worn, from its door to the next way.

use super::{Lot, Town, apart};
use crate::catalogue::{CatalogueEntry, by_slug};
use crate::pds::{Generator, SlideTerm, SpinTerm};
use crate::room::land::Frame;
use crate::room::paths::{closest_on, off_segment};
use crate::room::settlement::{SettlementCluster, SettlementMember};

/// How far off the next way may be (m): what is farther has no way to it.
const FARTHEST: f32 = 45.0;

/// How far such a way leads straight out of its door (m).
const STRAIGHT: f32 = 2.5;

/// How far it goes into the way it comes to, and how near it may go by what
/// stands (m).
const INTO: f32 = 0.8;
const BY: f32 = 1.0;

/// Where `entry`'s door to the street is, in its own frame and at its own
/// size: the middle of the front-most hinges. Its parents' turns are not
/// asked, as a house's leaves hang on what stands straight.
fn door(entry: &dyn CatalogueEntry) -> Option<[f32; 2]> {
    fn walk(node: &Generator, under: [f32; 2], out: &mut Vec<[f32; 2]>) {
        let [x, _, z] = node.transform.translation.0;
        let at = [under[0] + x, under[1] + z];
        let turns = |term: &SpinTerm| matches!(term, SpinTerm::Opens { .. });
        let slides = |term: &SlideTerm| matches!(term, SlideTerm::Opens { .. });
        if node.spin.iter().flat_map(|spin| &spin.terms).any(turns)
            || (node.slide.iter().flat_map(|slide| &slide.terms)).any(slides)
        {
            out.push(at);
        }
        for child in &node.children {
            walk(child, at, out);
        }
    }
    entry.walk_in()?;
    let mut hinges = Vec::new();
    walk(&entry.build(""), [0.0; 2], &mut hinges);
    let front = *hinges.iter().min_by(|a, b| a[1].total_cmp(&b[1]))?;
    hinges.retain(|at| at[1] < front[1] + 0.5 && (at[0] - front[0]).abs() < 2.5);
    let count = hinges.len() as f32;
    Some([0, 1].map(|axis| hinges.iter().map(|at| at[axis]).sum::<f32>() / count))
}

/// The point of `square` nearest `p`.
fn of_square(square: &Lot, p: [f32; 2]) -> [f32; 2] {
    let [x, z] = square.frame.own(p);
    let [w, d] = square.half;
    square.frame.out([x.clamp(-w, w), z.clamp(-d, d)])
}

/// Whether a way may go from `a` to `b` by all that stands: the houses, the
/// fields, and the buildings and small things but for the house `own`.
fn is_clear(town: &Town, place: &SettlementCluster, own: [f32; 2], [a, b]: [[f32; 2]; 2]) -> bool {
    let steps = apart(a, b).ceil().max(1.0) as usize;
    let mut on = (0..=steps).map(|k| {
        let share = k as f32 / steps as f32;
        [0, 1].map(|axis| a[axis] + (b[axis] - a[axis]) * share)
    });
    let plots = || town.plots.iter().chain(&town.broken);
    let others = place.landmark.iter();
    let mut others = others.chain(&place.secondaries).chain(&place.props);
    others.all(|one| one.offset == own || off_segment(one.offset, a, b) >= one.clearance)
        && on.all(|p| {
            plots().all(|plot| plot.lot.off(p) >= BY)
                && town.fields.iter().all(|field| field.off(p) > 0.0)
        })
}

/// The ways to the open doors of `place`, each from the door out.
pub fn trodden(town: &Town, place: &SettlementCluster) -> Vec<Vec<[f32; 2]>> {
    let stands = || {
        let others = town.stands.iter().chain(&town.shore_stands);
        std::iter::once(&town.landmark).chain(others)
    };
    let to = |one: &SettlementMember| {
        let door = door(by_slug(one.slug)?)?;
        let stand = stands().find(|stand| stand.frame.at == one.offset)?;
        // A member is turned and never mirrored.
        let house = Frame::new(one.offset, stand.frame.ahead);
        let out = |forward: f32| {
            let [x, z] = door.map(|metres| metres * one.scale);
            house.out([x, z - forward])
        };
        let (from, before) = (out(0.0), out(STRAIGHT));
        // Each way and each square where it is nearest, and how far in it
        // begins to be one.
        let streets = town.streets.iter().filter_map(|street| {
            let points = street.line.windows(2);
            let near = points.map(|pair| closest_on(before, pair[0], pair[1]));
            let near = near.min_by(|a, b| apart(*a, before).total_cmp(&apart(*b, before)))?;
            Some((near, (street.painted * 0.5 - INTO).max(0.0)))
        });
        let squares = town.squares.iter();
        let squares = squares.map(|square| (of_square(square, before), -INTO));
        let mut ends: Vec<([f32; 2], f32)> = streets
            .chain(squares)
            .map(|(at, half)| (at, apart(at, before) - half))
            .filter(|(at, left)| *left <= FARTHEST && house.own(*at)[1] < door[1] * one.scale + BY)
            .collect();
        ends.sort_by(|a, b| a.1.total_cmp(&b.1));
        ends.into_iter().find_map(|(at, left)| {
            let whole = apart(at, before);
            if left <= 0.0 || whole < 1e-3 {
                return Some(vec![from, before]);
            }
            let share = (left / whole).min(1.0);
            let end = [0, 1].map(|k| before[k] + (at[k] - before[k]) * share);
            is_clear(town, place, one.offset, [before, end]).then(|| vec![from, before, end])
        })
    };
    let built = place.landmark.iter().chain(&place.secondaries);
    built.filter_map(to).collect()
}
