//! What is left of a town: its plan can still be read off its streets, the
//! floors of its houses and the walls that stand, and most of the houses are
//! gone. Trees stand where
//! people traded, the great house looks over it broken, and in one corner
//! somebody lives here again.
//!
//! Three towns that were: one laid out in blocks, one along a great way that
//! ends at the great house, and one in rings round it.

use super::style::{Front, Style};
use super::{Arrival, Lot, Plot, Row, Side, Site, Town, Use, along, length};
use crate::room::land::Frame;
use crate::room::layout::Layout;
use crate::seeded::Sliders;

const TURN: f32 = std::f32::consts::TAU;

/// The most floors painted where houses stood: each is a strip of paving.
const MOST_FLOORS: usize = 34;

/// The fewest houses that still stand.
const LEAST: usize = 9;

pub(super) fn reach(sliders: Sliders, style: &Style) -> [f32; 2] {
    let more = if style.perched {
        0.0
    } else {
        style.landmark.radius * 0.6
    };
    [
        80.0 + 40.0 * sliders.settled,
        72.0 + 30.0 * sliders.settled + more,
    ]
}

/// A street of the town that was.
struct Old {
    line: Vec<[f32; 2]>,
    width: f32,
    /// The share of its houses that still stand.
    left: f32,
}

pub(super) fn plan(mut s: Site<'_>) -> Town {
    let [hx, hz] = s.seat.half;
    let settled = s.sliders.settled;
    let manner = s.roll.count(0, 2);
    let perched = s.perched();
    let radius = s.style.landmark.radius;
    let house = if perched {
        s.seat.frame.own(s.land.perches[0].frame.at)
    } else if manner == 2 {
        [0.0, -hz * 0.12]
    } else {
        [s.roll.near(0.0, 10.0), -hz + radius + 2.0]
    };
    if !perched {
        s.landmark(house, [0.0, 1.0]);
    }
    // The town ends before the great house, or at the ground's edge.
    let back = if perched {
        -hz + 4.0
    } else {
        house[1] + radius + 4.0
    };
    let gx = (house[0] * 0.5).clamp(-hx * 0.25, hx * 0.25) + s.roll.near(0.0, 8.0);
    let gate = [gx, hz + 2.0];
    let broad = 7.0 + 2.0 * settled;
    let share = s.roll.between(0.24, 0.36) + 0.14 * settled;

    let mut old: Vec<Old> = Vec::new();
    let mut squares: Vec<Lot> = Vec::new();
    match manner {
        0 => blocks(&mut s, gate, back, broad, share, &mut old, &mut squares),
        1 => great_way(
            &mut s,
            gate,
            [house[0], back],
            broad,
            share,
            &mut old,
            &mut squares,
        ),
        _ => {
            let middle = if perched {
                [gx * 0.5, -hz * 0.1]
            } else {
                house
            };
            let inner = if perched { 19.0 } else { radius + 9.0 };
            rings(
                &mut s,
                gate,
                middle,
                inner,
                broad,
                share,
                &mut old,
                &mut squares,
            );
        }
    }
    if perched {
        let foot = s.seat.frame.own(s.land.perches[0].way[0]);
        let from = squares[0].frame.at;
        let from = s.seat.frame.own(from);
        let line = s.street(&[from, foot], 4.6, true);
        old.push(Old {
            line,
            width: 4.6,
            left: share * 0.5,
        });
    }

    if manner == 0 && !perched {
        let from = s.seat.frame.own(squares[0].frame.at);
        let ends = [
            [from[0], from[1] - squares[0].half[1] + 1.0],
            [house[0], back],
        ];
        let line = s.street(&ends, broad, true);
        old.push(Old {
            line,
            width: broad,
            left: share,
        });
    }

    // The visitor stands in the first of the broken street, the town gate's
    // side at their back.
    let main = old[0].line.clone();
    let (start, run) = along(&main, 0.0);
    let back_off = s.roll.between(14.0, 20.0);
    let landing = s.before(start, run, back_off);
    s.way(vec![landing, start], broad * 0.7, false);
    let toward = along(&main, length(&main) * 0.7).0;
    let court = Frame::new(landing, [toward[0] - landing[0], toward[1] - landing[1]]);
    s.keep(Lot {
        frame: court.sub([0.0, -3.0], [0.0, -1.0]),
        half: [18.0, 13.0],
    });

    // Somebody lives here: before the houses take the ground.
    let side = s.roll.side();
    let spots = [
        (0.5, 0.45),
        (0.62, 0.2),
        (0.72, 0.5),
        (0.45, 0.7),
        (0.8, 0.0),
        (0.85, 0.75),
        (0.6, -0.3),
        (0.95, 0.35),
    ];
    for (x, z) in spots {
        if [side, -side]
            .iter()
            .any(|&side| camp(&mut s, [side * hx * x, hz * z], side))
        {
            break;
        }
    }

    // Two public buildings, wherever the squares have a side free.
    for square in squares.clone() {
        let corner = s.roll.side();
        let at = s.seat.frame.own(
            square
                .frame
                .out([corner * (square.half[0] + 13.0), s.roll.near(0.0, 6.0)]),
        );
        s.stand(at, [-corner, 0.0], 5.0, 13.0);
    }

    // And along the ways the land widened for houses.
    for (line, _) in &s.land.lined {
        old.push(Old {
            line: line.clone(),
            width: super::LAND_WAY,
            left: share * 0.7,
        });
    }
    let mut floors = 0;
    for (k, street) in old.iter().enumerate() {
        for side in Side::BOTH {
            let front = if k == 0 { Front::Square } else { Front::Street };
            let left = Row {
                filled: street.left,
                gap: (0.5, 2.5),
                ..Row::close(front)
            };
            remains(&mut s, &street.line, street.width, side, left, &mut floors);
        }
    }

    // The wood has come back: on the squares, on the floors, and in between.
    for square in &squares {
        let round = square.half[0].min(square.half[1]);
        let count = 5 + (round * 0.3) as usize;
        for k in 0..count {
            let turn = (k as f32 + s.roll.between(0.0, 0.8)) / count as f32 * TURN;
            let (off, size) = (s.roll.between(0.4, 0.92), s.roll.between(0.7, 1.15));
            let p = square.frame.out([
                square.half[0] * off * libm::sinf(turn),
                square.half[1] * off * libm::cosf(turn),
            ]);
            grown(&mut s, p, size, 3.4);
        }
        let own = s.seat.frame.own(square.frame.at);
        s.thing(own, [0.0, 1.0], 3.2, Use::Centre);
    }
    for _ in 0..46 {
        let p = [s.roll.near(0.0, hx * 1.05), s.roll.between(-hz, hz * 1.1)];
        let size = s.roll.between(0.55, 1.1);
        let p = s.out(p);
        s.tree(p, size);
    }
    s.yards(0.8);
    s.wayside(&main, broad, 17.0);

    let gate_right = s.roll.side() > 0.0;
    s.done(Arrival {
        at: landing,
        toward,
        layout: Layout::Forecourt,
        gate_right,
    })
}

/// A town in blocks: a main street, its square, and streets that cross.
fn blocks(
    s: &mut Site<'_>,
    gate: [f32; 2],
    back: f32,
    broad: f32,
    share: f32,
    old: &mut Vec<Old>,
    squares: &mut Vec<Lot>,
) {
    let [hx, _] = s.seat.half;
    let block = s.roll.between(38.0, 46.0);
    let half = [s.roll.between(15.0, 20.0), s.roll.between(13.0, 17.0)];
    let z = (back + half[1] + 20.0).max(gate[1] - 2.6 * block);
    squares.push(s.square([gate[0], z], half));
    let line = s.street(&[gate, [gate[0], z + half[1] - 1.0]], broad, true);
    old.push(Old {
        line,
        width: broad,
        left: share + 0.2,
    });
    // Streets beside it, and streets across, square to them all.
    for side in [-1.0, 1.0] {
        let x = gate[0] + side * block * s.roll.between(0.95, 1.1);
        let short = s.roll.between(0.0, 16.0);
        let line = s.street(&[[x, gate[1] - 8.0 - short], [x, back + 6.0]], 5.0, true);
        old.push(Old {
            line,
            width: 5.0,
            left: share,
        });
    }
    let mut at = z;
    while at < gate[1] - 20.0 {
        for side in [-1.0, 1.0] {
            let from = if at == z { half[0] - 1.0 } else { 0.0 };
            let out = (hx - 12.0) * s.roll.between(0.82, 1.0);
            let line = s.street(&[[gate[0] + side * from, at], [side * out, at]], 5.0, true);
            old.push(Old {
                line,
                width: 5.0,
                left: share,
            });
        }
        at += block;
    }
}

/// One great way to the great house, a court half way, lanes off it.
fn great_way(
    s: &mut Site<'_>,
    gate: [f32; 2],
    end: [f32; 2],
    broad: f32,
    share: f32,
    old: &mut Vec<Old>,
    squares: &mut Vec<Lot>,
) {
    let [hx, _] = s.seat.half;
    let on = |share: f32| [0, 1].map(|i| gate[i] + (end[i] - gate[i]) * share);
    let half = [s.roll.between(17.0, 22.0), s.roll.between(10.0, 14.0)];
    let court = on(s.roll.between(0.52, 0.62));
    squares.push(s.square(court, half));
    let wide = broad + 2.0;
    let line = s.street(&[gate, [court[0], court[1] + half[1]]], wide, true);
    old.push(Old {
        line,
        width: wide,
        left: share + 0.24,
    });
    let line = s.street(&[[court[0], court[1] - half[1]], end], wide, true);
    // What lined the great way stands in pairs down both its sides.
    s.wayside(&line, wide, 6.0);
    old.push(Old {
        line,
        width: wide,
        left: share,
    });
    for k in 0..5 {
        let (from, side) = (
            on(0.16 + 0.16 * k as f32),
            if k % 2 == 0 { 1.0 } else { -1.0 },
        );
        let (out, bend) = (
            s.roll.between(0.78, 1.0) * (hx - 5.0),
            s.roll.near(0.0, 16.0),
        );
        if (from[1] - court[1]).abs() > half[1] + 6.0 {
            let line = s.street(
                &[
                    from,
                    [(from[0] + side * out) * 0.5, from[1] + bend * 0.2],
                    [side * out, from[1] + bend],
                ],
                4.6,
                k < 3,
            );
            old.push(Old {
                line,
                width: 4.6,
                left: share,
            });
        }
    }
}

/// Rings of streets round the middle, and ways that lead in.
#[allow(clippy::too_many_arguments)]
fn rings(
    s: &mut Site<'_>,
    gate: [f32; 2],
    middle: [f32; 2],
    inner: f32,
    broad: f32,
    share: f32,
    old: &mut Vec<Old>,
    squares: &mut Vec<Lot>,
) {
    let [hx, hz] = s.seat.half;
    let half = [inner * 0.72; 2];
    squares.push(s.square(middle, half));
    let line = s.street(&[gate, [middle[0], middle[1] + inner]], broad, true);
    old.push(Old {
        line,
        width: broad,
        left: share + 0.2,
    });
    let most = (hx - 8.0).min(hz - 2.0);
    let mut round = inner + 3.0;
    let mut k = 0;
    while round < most {
        // A ring with a piece fallen out of it, never the same.
        let (from, long) = (s.roll.between(0.0, TURN), s.roll.between(0.68, 0.94));
        let steps = 18;
        let points: Vec<[f32; 2]> = (0..=steps)
            .map(|i| {
                let turn = from + TURN * long * i as f32 / steps as f32;
                [
                    middle[0] + round * libm::sinf(turn),
                    middle[1] + round * libm::cosf(turn) * 0.94,
                ]
            })
            .collect();
        let line = s.street(&points, 4.8, true);
        old.push(Old {
            line,
            width: 4.8,
            left: share,
        });
        round += s.roll.between(33.0, 38.0);
        k += 1;
        if k == 3 {
            break;
        }
    }
    for k in 0..3 {
        let turn = TURN * (0.27 + 0.23 * k as f32) + s.roll.near(0.0, 0.12);
        let on = |out: f32| {
            [
                middle[0] + out * libm::sinf(turn),
                middle[1] + out * libm::cosf(turn) * 0.94,
            ]
        };
        let line = s.street(&[on(inner), on(most)], 4.6, k == 1);
        old.push(Old {
            line,
            width: 4.6,
            left: share * 0.7,
        });
    }
}

/// The houses along `line`, `row.filled` of them standing. Of the rest a
/// floor is left, or what fell on it, or a tree.
fn remains(
    s: &mut Site<'_>,
    line: &[[f32; 2]],
    width: f32,
    side: Side,
    row: Row,
    floors: &mut usize,
) {
    let end = length(line);
    let mut at = 2.0;
    let mut lots = 0;
    while at < end && s.plots.len() + s.broken.len() < super::MOST_HOUSES {
        let house = s.style.house(row.front, s.sliders, &mut s.roll);
        lots += 1;
        let (gap, stands, what, size) = (
            s.roll.between(row.gap.0, row.gap.1),
            s.roll.chance(row.filled),
            s.roll.unit(),
            s.roll.between(0.6, 1.1),
        );
        // The tall ones fell first; and however little was left, some houses
        // near the gate have their roofs.
        let tall = house.fit.storeys > 4;
        let every = if tall { 4 } else { 2 };
        // The first the visitor sees on either hand are broken.
        let first = row.front == Front::Square && lots <= 2;
        let stands = !first && (stands && !tall || s.plots.len() < LEAST && lots % every == 0);
        let half = [house.fit.frontage_m() * 0.5, house.fit.depth_m() * 0.5];
        if at + half[0] * 2.0 > end + 1.0 {
            break;
        }
        let (spot, run) = along(line, at + half[0]);
        let out = side.out(run);
        let off = width * 0.5 + super::SETBACK + half[1];
        let lot = Lot {
            frame: Frame::new(
                [spot[0] + out[0] * off, spot[1] + out[1] * off],
                [-out[0], -out[1]],
            ),
            half,
        };
        if !s.free(&lot) {
            at += 3.0;
            continue;
        }
        s.take(lot, 0.5);
        if stands {
            s.plots.push(Plot {
                lot,
                kind: house.kind,
                fit: house.fit,
            });
        } else {
            if *floors < MOST_FLOORS {
                *floors += 1;
                s.squares.push(Lot {
                    half: [half[0] - 0.8, half[1] - 0.8],
                    ..lot
                });
            }
            // Of most of them some walls, in every third of those a tree.
            if what < 0.78 {
                s.broken.push(Plot {
                    lot,
                    kind: house.kind,
                    fit: house.fit,
                });
            }
            let inside = lot.frame.out([half[0] * (what - 0.4) * 0.5, half[1] * 0.2]);
            if what < 0.26 || what > 0.86 {
                grown(s, inside, size, 2.6);
            } else if what > 0.78 {
                s.thing(s.seat.frame.own(inside), [what - 0.8, 1.0], 1.6, Use::Yard);
            }
        }
        at += half[0] * 2.0 + gap;
    }
}

/// A tree that asked nobody: on a floor, on the square, only not in a wall,
/// on a way, or in another's crown.
fn grown(s: &mut Site<'_>, at: [f32; 2], size: f32, clear: f32) {
    let on_way = s.streets.iter().any(|street| {
        let steps = (length(&street.line) / 3.0) as usize;
        (0..=steps).any(|k| {
            super::apart(along(&street.line, k as f32 * 3.0).0, at) < street.width * 0.5 + 1.8
        })
    });
    let free = !on_way
        && s.plots.iter().all(|plot| plot.lot.off(at) > clear)
        && s.trees
            .iter()
            .all(|(other, _)| super::apart(*other, at) > 5.0)
        && s.things
            .iter()
            .all(|thing| super::apart(thing.stand.frame.at, at) > thing.stand.room + 1.2)
        && s.stands
            .iter()
            .chain(&s.landmark)
            .all(|stand| super::apart(stand.frame.at, at) > stand.room + 1.0);
    let ground = s.probe.footprint(at, 1.5);
    if free && ground.above_water > 0.8 && ground.steepest < 0.5 {
        s.trees.push((at, size));
    }
}

/// Those who live here now: a fire, shelters round it, their stores.
/// Whether there was room for them.
fn camp(s: &mut Site<'_>, at: [f32; 2], side: f32) -> bool {
    let ring = 9.5;
    let ground = Lot {
        frame: s.frame(at, [0.4, -1.0]),
        half: [ring + 3.0; 2],
    };
    if !s.carries(&ground) || s.taken.iter().any(|(lot, _)| lot.meets(&ground, 0.0)) {
        return false;
    }
    s.squares.push(Lot {
        half: [ring * 0.5; 2],
        ..ground
    });
    s.thing(at, [0.0, 1.0], 2.2, Use::Fire);
    for k in 0..7 {
        let turn = (k as f32 + s.roll.near(0.5, 0.2)) / 7.0 * TURN;
        let (off, stores) = (ring * s.roll.between(0.95, 1.12), s.roll.chance(0.3));
        let out = [libm::sinf(turn), libm::cosf(turn)];
        // Open to the town's side.
        if out[0] * side > -0.8 {
            let spot = [at[0] + out[0] * off, at[1] + out[1] * off];
            let ahead = [-out[0], -out[1]];
            if stores || !s.hut(spot, ahead, 4.4) {
                s.thing(spot, ahead, 2.4, Use::Yard);
            }
        }
    }
    s.keep(ground);
    true
}

#[cfg(test)]
mod tests {
    use crate::room::land::proof;
    use crate::seeded::PlaceKind;

    #[test]
    fn ruins_can_be_read_on_every_land() {
        proof::places(PlaceKind::Ruins, 0..120);
    }
}
