//! Footprints a theme's houses do not fit, made into ones they do (#2162).
//!
//! The survey has a row house for itself, five metres wide, and the themes'
//! narrowest is wider: whole terraces were left out of the city, and lay as
//! bare paving in their gardens. [`terraces`] joins such neighbours into the
//! one long footprint their row is. And a building of wings - an L round its
//! yard, a comb - has houses along one front and bare paving on the rest, or
//! none at all where its rows all missed it: [`wing`] is the widest of its
//! wings nothing stands on yet, for more houses to stand on.

use std::collections::HashMap;

use geodata::berlin::BuildingUse;

use crate::terrain::geo::street_level::{CoreBuilding, contains};

use super::buildings::{OrientedBox, Slot, oriented_box, street_box};

/// A house narrower than this on its street (m) stands in a row with its
/// neighbours: narrower than the themes' houses are drawn.
const NARROW_M: f32 = 8.0;

/// How far apart two houses of one row may stand along it, and how far one
/// may stand back from the other (m).
const GAP_M: f32 = 0.8;
const BACK_M: f32 = 1.5;

/// How far out of line with each other they may be turned, as the sine of
/// the angle.
const OUT_OF_LINE: f32 = 0.05;

/// The side of the buckets neighbours are looked for in (m): wider than a
/// narrow house and its gap.
const BUCKET_M: f32 = 12.0;

/// `a` across `b`, and `a` along `b`.
fn across_along(a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    (a.0 * b.1 - a.1 * b.0, a.0 * b.0 + a.1 * b.1)
}

/// `bx` as a footprint: a ring.
fn ring(bx: &OrientedBox) -> Vec<(f32, f32)> {
    let (along, half) = (bx.along, (bx.half_length, bx.half_depth));
    let corner = |u: f32, v: f32| {
        (
            bx.centre.0 + along.0 * u * half.0 - along.1 * v * half.1,
            bx.centre.1 + along.1 * u * half.0 + along.0 * v * half.1,
        )
    };
    vec![
        corner(-1.0, -1.0),
        corner(1.0, -1.0),
        corner(1.0, 1.0),
        corner(-1.0, 1.0),
        corner(-1.0, -1.0),
    ]
}

/// `building` with `bx` for its footprint.
fn on(building: &CoreBuilding, bx: &OrientedBox) -> CoreBuilding {
    CoreBuilding {
        outline: ring(bx),
        area: 4.0 * bx.half_length * bx.half_depth,
        ..building.clone()
    }
}

/// `buildings`, each row of narrow houses among them one building: as long as
/// all of them, as deep as they are, with the first's storeys and its name.
pub(super) fn terraces(buildings: &[CoreBuilding]) -> Vec<CoreBuilding> {
    let narrow: Vec<(usize, OrientedBox)> = buildings
        .iter()
        .enumerate()
        .filter(|(_, b)| b.usage == BuildingUse::Residential)
        .filter_map(|(i, b)| Some((i, street_box(&b.outline, b.street_yaw)?)))
        .filter(|(_, bx)| 2.0 * bx.half_length < NARROW_M && bx.half_depth > bx.half_length * 0.6)
        .collect();
    let bucket =
        |(x, z): (f32, f32)| ((x / BUCKET_M).floor() as i32, (z / BUCKET_M).floor() as i32);
    let mut near: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    for (k, (_, bx)) in narrow.iter().enumerate() {
        near.entry(bucket(bx.centre)).or_default().push(k);
    }
    let beside = |a: usize, b: usize| {
        let ((i, a), (j, b)) = (&narrow[a], &narrow[b]);
        let off = (b.centre.0 - a.centre.0, b.centre.1 - a.centre.1);
        let (back, along) = across_along(off, a.along);
        let (turned, _) = across_along(a.along, b.along);
        buildings[*i].storeys == buildings[*j].storeys
            && turned.abs() < OUT_OF_LINE
            && back.abs() < BACK_M
            && along.abs() < a.half_length + b.half_length + GAP_M
    };
    // Each row from one of its houses on, neighbour by neighbour.
    let mut row_of: Vec<Option<usize>> = vec![None; narrow.len()];
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for first in 0..narrow.len() {
        if row_of[first].is_some() {
            continue;
        }
        let row = rows.len();
        row_of[first] = Some(row);
        let mut houses = vec![first];
        let mut next = 0;
        while let Some(&house) = houses.get(next) {
            next += 1;
            let (col, line) = bucket(narrow[house].1.centre);
            for bucket in (-1..=1).flat_map(|dx| (-1..=1).map(move |dz| (col + dx, line + dz))) {
                for &other in near.get(&bucket).into_iter().flatten() {
                    if row_of[other].is_none() && beside(house, other) {
                        row_of[other] = Some(row);
                        houses.push(other);
                    }
                }
            }
        }
        rows.push(houses);
    }
    let mut joined = vec![false; buildings.len()];
    let mut long = Vec::new();
    for mut houses in rows.into_iter().filter(|houses| houses.len() > 1) {
        // By name, so that the sums below are everywhere the same.
        houses.sort_by(|&a, &b| buildings[narrow[a].0].id.cmp(&buildings[narrow[b].0].id));
        let (first, lead) = &narrow[houses[0]];
        let (mut from, mut to) = (f32::MAX, f32::MIN);
        let (mut back, mut deep) = (0.0, 0.0);
        for &house in &houses {
            let (i, bx) = &narrow[house];
            joined[*i] = true;
            let off = (bx.centre.0 - lead.centre.0, bx.centre.1 - lead.centre.1);
            let (aside, along) = across_along(off, lead.along);
            (from, to) = (
                from.min(along - bx.half_length),
                to.max(along + bx.half_length),
            );
            // The other way round across a box than `across_along` has it.
            back -= aside / houses.len() as f32;
            deep += bx.half_depth / houses.len() as f32;
        }
        let (middle, along) = ((from + to) / 2.0, lead.along);
        let terrace = OrientedBox {
            centre: (
                lead.centre.0 + along.0 * middle - along.1 * back,
                lead.centre.1 + along.1 * middle + along.0 * back,
            ),
            along,
            half_length: (to - from) / 2.0,
            half_depth: deep,
        };
        long.push(on(&buildings[*first], &terrace));
    }
    let alone = buildings.iter().zip(joined).filter(|(_, joined)| !joined);
    alone.map(|(b, _)| b.clone()).chain(long).collect()
}

/// How finely [`wing`] looks for the widest place of a footprint: so many
/// places each way across its box.
const PLACES: usize = 16;

/// How often it halves its step about the widest it has found.
const NEARER: usize = 5;

/// How long a wing it follows, and in what steps (m).
const LONGEST_M: f32 = 60.0;
const STEP_M: f32 = 0.5;

/// Half the width of the narrowest wing houses are stood on (m).
const WING_M: f32 = 2.5;

/// `building` with its widest wing alone for its footprint, of those nothing
/// of `stand` stands on: the box, square to its longest edge, about the place
/// that lies farthest from all its edges and from what stands. None where
/// what is left is too narrow for a house.
pub(super) fn wing(building: &CoreBuilding, stand: &[Slot]) -> Option<CoreBuilding> {
    let outline = &building.outline;
    let lots: Vec<Vec<(f32, f32)>> = stand
        .iter()
        .map(|slot| {
            let (half_length, half_depth) = slot.half();
            ring(&OrientedBox {
                centre: slot.at,
                along: (libm::cosf(slot.yaw), -libm::sinf(slot.yaw)),
                half_length,
                half_depth,
            })
        })
        .collect();
    let free =
        |spot: (f32, f32)| contains(outline, spot) && !lots.iter().any(|lot| contains(lot, spot));
    let bx = oriented_box(outline)?;
    let axes = [bx.along, (-bx.along.1, bx.along.0)];
    let place = |(u, v): (f32, f32)| {
        (
            bx.centre.0 + axes[0].0 * u + axes[1].0 * v,
            bx.centre.1 + axes[0].1 * u + axes[1].1 * v,
        )
    };
    // The widest place of a grid, and then of ever nearer ones about it.
    let mut widest = (0.0, (0.0, 0.0));
    let look = |widest: &mut (f32, (f32, f32)), at: (f32, f32)| {
        let spot = place(at);
        if free(spot) {
            let room =
                (lots.iter()).fold(room(outline, spot), |least, lot| least.min(room(lot, spot)));
            if room > widest.0 {
                *widest = (room, at);
            }
        }
    };
    let (wide, deep) = (bx.half_length * 2.0, bx.half_depth * 2.0);
    for row in 0..PLACES {
        for col in 0..PLACES {
            let at = |k: usize| (k as f32 + 0.5) / PLACES as f32 - 0.5;
            look(&mut widest, (at(col) * wide, at(row) * deep));
        }
    }
    let mut step = (wide / PLACES as f32, deep / PLACES as f32);
    for _ in 0..NEARER {
        step = (step.0 / 2.0, step.1 / 2.0);
        let (u, v) = widest.1;
        for (right, back) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            look(
                &mut widest,
                (u + right as f32 * step.0, v + back as f32 * step.1),
            );
        }
    }
    let (room, at) = widest;
    let place = place(at);
    // From there down the wing and up it, along either axis. The widest place
    // may be where two wings meet, which is wider than either by the root of
    // two: a box as wide as they are runs on down the longer.
    let reach = |half: f32, along: (f32, f32), way: f32| {
        let mut out = half;
        while out < LONGEST_M {
            let next = out + STEP_M;
            let inside = [-half, 0.0, half].into_iter().all(|aside| {
                let (u, v) = (next * way, aside);
                free((
                    place.0 + along.0 * u - along.1 * v,
                    place.1 + along.1 * u + along.0 * v,
                ))
            });
            if !inside {
                break;
            }
            out = next;
        }
        out
    };
    let mut best: Option<OrientedBox> = None;
    for half in [room * 0.96, room * 0.68] {
        for along in axes {
            if half < WING_M {
                continue;
            }
            let (ahead, behind) = (reach(half, along, 1.0), reach(half, along, -1.0));
            let middle = (ahead - behind) / 2.0;
            let bx = OrientedBox {
                centre: (place.0 + along.0 * middle, place.1 + along.1 * middle),
                along,
                half_length: (ahead + behind) / 2.0,
                half_depth: half,
            };
            let ground = |bx: &OrientedBox| bx.half_length * bx.half_depth;
            if best.as_ref().is_none_or(|best| ground(&bx) > ground(best)) {
                best = Some(bx);
            }
        }
    }
    best.map(|bx| on(building, &bx))
}

/// How far `(x, z)` lies from the nearest of `outline`'s edges (m).
fn room(outline: &[(f32, f32)], (x, z): (f32, f32)) -> f32 {
    let far2 = outline
        .windows(2)
        .map(|w| {
            let (dx, dz) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let (px, pz) = (x - w[0].0, z - w[0].1);
            let on = ((px * dx + pz * dz) / (dx * dx + dz * dz).max(1e-6)).clamp(0.0, 1.0);
            let (px, pz) = (px - dx * on, pz - dz * on);
            px * px + pz * pz
        })
        .fold(f32::MAX, f32::min);
    far2.sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use geodata::berlin::Development;

    fn house(id: &str, outline: Vec<(f32, f32)>, street_yaw: f32) -> CoreBuilding {
        CoreBuilding {
            id: id.into(),
            outline,
            usage: BuildingUse::Residential,
            storeys: Some(3),
            peak_storeys: Some(3),
            area: 60.0,
            street_yaw,
            development: Some(Development::RowHouses),
        }
    }

    /// The box of a footprint `turn` round from the axes.
    fn boxed(centre: (f32, f32), turn: f32, half: (f32, f32)) -> Vec<(f32, f32)> {
        ring(&OrientedBox {
            centre,
            along: (turn.cos(), turn.sin()),
            half_length: half.0,
            half_depth: half.1,
        })
    }

    /// Eight houses of 5.1 m side by side are a terrace of 40.8 m, whichever
    /// way they stand, each stepped back a little from the last; one across
    /// the street and one turned aside are not of it.
    #[test]
    fn narrow_houses_in_a_row_are_one_terrace() {
        for turn in [0.0f32, 0.7, 2.0] {
            let at = |u: f32, v: f32| {
                let (s, c) = turn.sin_cos();
                (100.0 + c * u - s * v, -40.0 + s * u + c * v)
            };
            // Its street across its front: local -Z turned by this yaw.
            let front = (-turn.sin(), turn.cos());
            let yaw = (-front.0).atan2(-front.1);
            let mut all: Vec<CoreBuilding> = (0..8)
                .map(|k| {
                    let back = if k % 2 == 0 { 0.2 } else { -0.2 };
                    let place = at(k as f32 * 5.1, back);
                    house(&format!("row {k}"), boxed(place, turn, (2.55, 6.1)), yaw)
                })
                .collect();
            all.push(house(
                "across",
                boxed(at(5.0, 30.0), turn, (2.55, 6.1)),
                yaw,
            ));
            all.push(house("wide", boxed(at(47.0, 0.0), turn, (6.0, 6.1)), yaw));
            let joined = terraces(&all);
            assert_eq!(joined.len(), 3, "turned by {turn}");
            let terrace = joined.last().unwrap();
            assert_eq!(&*terrace.id, "row 0");
            let bx = street_box(&terrace.outline, yaw).unwrap();
            assert!((bx.half_length - 20.4).abs() < 0.05, "{bx:?}");
            assert!((bx.half_depth - 6.1).abs() < 0.05, "{bx:?}");
            let middle = at(3.5 * 5.1, 0.0);
            let off = (bx.centre.0 - middle.0, bx.centre.1 - middle.1);
            assert!(off.0.abs().max(off.1.abs()) < 0.05, "{off:?}");
            // The same whatever order the survey has them in.
            all.reverse();
            let again = terraces(&all);
            assert_eq!(again.last().unwrap().outline, terrace.outline);
        }
    }

    /// An L round a yard has its wider wing, and a plain house itself.
    #[test]
    fn a_building_of_wings_has_its_widest() {
        // 30 m of a wing 9 m deep, and one of 6 m down its left end.
        let l = vec![
            (0.0, 0.0),
            (30.0, 0.0),
            (30.0, 9.0),
            (6.0, 9.0),
            (6.0, 25.0),
            (0.0, 25.0),
            (0.0, 0.0),
        ];
        let found = wing(&house("l", l.clone(), 0.0), &[]).expect("a wing");
        let bx = oriented_box(&found.outline).unwrap();
        assert!(
            bx.half_length > 12.0 && (3.9..=4.5).contains(&bx.half_depth),
            "{bx:?}"
        );
        for corner in &found.outline {
            let inward = |c: f32, middle: f32| c + (middle - c) * 0.02;
            let corner = (inward(corner.0, bx.centre.0), inward(corner.1, bx.centre.1));
            assert!(contains(&l, corner), "{corner:?} outside");
        }
        let plain = wing(
            &house("plain", boxed((3.0, 4.0), 0.4, (10.0, 5.0)), 0.0),
            &[],
        )
        .unwrap();
        let bx = oriented_box(&plain.outline).unwrap();
        assert!(
            (bx.half_length - 10.0).abs() < 1.0 && (bx.half_depth - 5.0).abs() < 0.8,
            "{bx:?}"
        );
    }
}
