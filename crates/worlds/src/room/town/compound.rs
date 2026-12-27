//! A few large buildings in a yard of their own: a road runs up to a gate
//! between rows of trees, a court opens behind it, halls stand round the
//! court, and at its head, on the axis of all of it, what the place is there
//! for. A few dwellings of those who work there line the road outside.
//!
//! Three kinds, by the seed: one court with halls on three sides; a long
//! avenue of halls in pairs; or two courts, one beside the other, the second
//! a working yard.

use super::style::{Front, Style};
use super::{Arrival, Lot, Row, Side, Site, Town, Use, along, length};
use crate::catalogue::{StreetFit, StreetKind};
use crate::room::land::Frame;
use crate::room::layout::Layout;
use crate::seeded::{Sliders, ThemeArchetype};

/// The road outside the gate (m).
const ROAD: f32 = 46.0;

pub(super) fn reach(sliders: Sliders, style: &Style) -> [f32; 2] {
    let more = if style.perched {
        0.0
    } else {
        style.landmark.radius
    };
    [
        84.0 + 30.0 * sliders.settled,
        76.0 + 24.0 * sliders.settled + more * 0.7,
    ]
}

/// The most small things that stand about: some styles' are a hundred parts
/// each.
const MOST_THINGS: usize = 20;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Court,
    Avenue,
    Yards,
}

/// A hall of the style's own: long and low, or a tall block where the people
/// of the theme build those.
fn hall(s: &mut Site<'_>) -> (StreetKind, StreetFit) {
    let (tall, wide, high) = (s.roll.unit(), s.roll.unit(), s.roll.unit());
    let city = matches!(
        s.style.theme,
        ThemeArchetype::ModernCity | ThemeArchetype::Cyberpunk | ThemeArchetype::CivicCampus
    );
    if city && tall < 0.4 {
        let fit = StreetFit::new(24, 14, 4 + (high * 3.0) as u8, false);
        return (StreetKind::Block, fit.snapped(StreetKind::Block));
    }
    let fit = StreetFit::new(if wide < 0.68 { 24 } else { 16 }, 16, 1, false);
    (StreetKind::Hall, fit.snapped(StreetKind::Hall))
}

/// Halls side by side along the line from `a` to `b` of the seat, their
/// fronts along `ahead`.
fn wing(s: &mut Site<'_>, a: [f32; 2], b: [f32; 2], ahead: [f32; 2], gap: f32) {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let long = (dx * dx + dz * dz).sqrt();
    let mut at = 0.0;
    // Every place of a wing takes its dice.
    for _ in 0..4 {
        let (kind, fit) = hall(s);
        let half = fit.frontage_m() * 0.5;
        if at + half * 2.0 > long + 2.0 {
            continue;
        }
        let share = (at + half) / long;
        s.house_at([a[0] + dx * share, a[1] + dz * share], ahead, kind, fit);
        at += half * 2.0 + gap;
    }
}

pub(super) fn plan(mut s: Site<'_>) -> Town {
    let [hx, hz] = s.seat.half;
    let wealth = s.sliders.settled;
    let kind = s.roll.pick(&[Kind::Court, Kind::Avenue, Kind::Yards]);
    let perched = s.perched();
    let radius = if perched {
        0.0
    } else {
        s.style.landmark.radius
    };
    let axis = s.roll.near(0.0, 6.0) + if kind == Kind::Yards { hx * 0.2 } else { 0.0 };

    // The court: its gate side, its half width, and its head.
    let gate = hz - ROAD;
    let head = -hz + 2.0 * radius + if perched { 14.0 } else { 6.0 };
    let half = match kind {
        Kind::Court => s.roll.between(24.0, 30.0) + 6.0 * wealth,
        Kind::Avenue => s.roll.between(13.0, 16.0),
        Kind::Yards => s.roll.between(19.0, 23.0) + 3.0 * wealth,
    };
    let (front, back) = match kind {
        Kind::Avenue => (gate - 4.0, head + 4.0),
        _ => (gate - 14.0, head + 6.0),
    };
    let middle = [axis, (front + back) * 0.5];
    let deep = ((front - back) * 0.5).max(10.0);
    // An avenue is paved from end to end; a court is a lawn, its head paved.
    let (heart, wide) = match kind {
        Kind::Avenue => (middle, [half, deep]),
        _ => ([axis, middle[1] - deep * 0.42], [half * 0.64, deep * 0.5]),
    };
    s.square(heart, wide);
    if !perched {
        s.landmark([axis, middle[1] - deep - radius - 3.0], [0.0, 1.0]);
    }

    // The road in, straight at the gate and on to the court.
    let width = 6.0 + 1.5 * wealth;
    let main = s.street(
        &[
            [axis, hz + 6.0],
            [axis, gate],
            [axis, heart[1] + wide[1] - 1.0],
        ],
        width,
        true,
    );
    let back_off = s.roll.between(17.0, 22.0);
    let landing = s.out([axis, hz + 6.0 + back_off]);
    s.way(vec![landing, main[0]], width * 0.85, true);
    let look = s.seat.frame.ahead;
    let forecourt = Frame::new(landing, look);
    s.keep(Lot {
        frame: forecourt.sub([0.0, -2.0], [0.0, -1.0]),
        half: [18.0, 13.0],
    });

    // Round the yard a way, and out of it at the head or to the sides.
    let lane = 4.4;
    let hand = s.roll.side();
    let (left, right) = (axis - half - 25.0, axis + half + 25.0);
    let ring = [
        [axis, gate + 5.0],
        [left.max(-hx + 3.0), gate + 5.0],
        [left.max(-hx + 3.0), middle[1] - deep * 0.7],
    ];
    s.street(&ring, lane, wealth > 0.4);
    let other = [
        [axis, gate + 5.0],
        [right.min(hx - 3.0), gate + 5.0],
        [right.min(hx - 3.0), middle[1] - deep * 0.7],
    ];
    s.street(&other, lane, wealth > 0.4);
    if perched {
        let foot = s.seat.frame.own(s.land.perches[0].way[0]);
        s.street(
            &[
                [axis, heart[1] - wide[1] + 1.0],
                [(axis + foot[0]) * 0.5, (middle[1] - deep + foot[1]) * 0.5],
                foot,
            ],
            lane + 1.0,
            true,
        );
    }

    if kind != Kind::Avenue {
        // Paths round the lawn, before the halls' doors, and trees on it.
        let (near, far, x) = (middle[1] + deep - 2.0, middle[1] - deep + 2.0, half - 2.0);
        for side in [-1.0, 1.0] {
            s.street(
                &[
                    [axis, near],
                    [axis + side * (x - 5.0), near],
                    [axis + side * x, near - 5.0],
                    [axis + side * x, far],
                ],
                3.4,
                true,
            );
        }
        let end = heart[1] + wide[1] + 5.0;
        for row in [0.42, 0.7] {
            let mut z = near - 6.5;
            while z > end {
                for side in [-1.0, 1.0] {
                    let size = s.roll.between(0.42, 0.6);
                    let at = s.out([axis + side * half * row, z]);
                    s.tree(at, size);
                }
                z -= 8.5;
            }
        }
        let frame = s.frame(middle, [0.0, -1.0]);
        s.keep(Lot {
            frame,
            half: [half, deep],
        });
    }

    // The second court, a working yard on the far side.
    let mut yard = None;
    if kind == Kind::Yards {
        let x = axis - half - 25.0 - 19.0;
        let lot = [x.max(-hx + 14.0), middle[1] + deep * 0.1];
        let wide = 13.0;
        yard = Some(s.square(lot, [wide, deep * 0.62]));
        s.street(
            &[[axis - half + 1.0, lot[1]], [lot[0] + wide - 1.0, lot[1]]],
            lane,
            true,
        );
    }

    // The theme's own large buildings first: at the head of the court on
    // both hands, and where the wings begin.
    let off = half + 13.5;
    let room = 12.5;
    let spots: [([f32; 2], [f32; 2]); 6] = match kind {
        Kind::Avenue => [
            ([axis - off, middle[1] - deep * 0.62], [1.0, 0.0]),
            ([axis + off, middle[1] + deep * 0.05], [-1.0, 0.0]),
            ([axis - off, middle[1] + deep * 0.7], [1.0, 0.0]),
            ([axis + off, middle[1] - deep * 0.8], [-1.0, 0.0]),
            ([axis + off, middle[1] + deep * 0.85], [-1.0, 0.0]),
            ([axis - off, middle[1] + deep * 0.05], [1.0, 0.0]),
        ],
        _ => [
            ([axis + hand * off, middle[1] - deep * 0.55], [-hand, 0.0]),
            ([axis - hand * off, middle[1] - deep * 0.55], [hand, 0.0]),
            ([axis + hand * off, middle[1] + deep * 0.75], [-hand, 0.0]),
            (
                [axis - hand * (radius + 16.0), middle[1] - deep - 14.0],
                [0.0, 1.0],
            ),
            (
                [axis + hand * (radius + 16.0), middle[1] - deep - 14.0],
                [0.0, 1.0],
            ),
            ([axis - hand * off, middle[1] + deep * 0.8], [hand, 0.0]),
        ],
    };
    // Each is dear to draw: the halls, which are not, fill the rest.
    let most = 3 + usize::from(wealth > 0.75);
    for (k, (at, ahead)) in spots.into_iter().enumerate() {
        if k < most {
            s.stand(at, ahead, 5.5, room);
        }
    }

    // The wings: halls down both sides, and across the front beside the gate.
    let line = half + 11.0;
    let (near, far) = (middle[1] + deep, middle[1] - deep);
    for side in [-1.0, 1.0] {
        let x = axis + side * line;
        wing(&mut s, [x, near], [x, far], [-side, 0.0], 3.0);
        let z = near + 10.0;
        wing(
            &mut s,
            [axis + side * (width * 0.5 + 5.0), z],
            [axis + side * (half + 22.0), z],
            [0.0, -1.0],
            3.0,
        );
    }
    if let Some(yard) = yard {
        let at = s.seat.frame.own(yard.frame.at);
        let [w, d] = yard.half;
        wing(
            &mut s,
            [at[0] - w - 10.0, at[1] + d],
            [at[0] - w - 10.0, at[1] - d],
            [1.0, 0.0],
            2.0,
        );
        wing(
            &mut s,
            [at[0] - w, at[1] - d - 10.0],
            [at[0] + w, at[1] - d - 10.0],
            [0.0, 1.0],
            2.0,
        );
    }

    // Those who live here: along the road in, and outside along the lanes.
    let row = Row {
        to: ROAD - 6.0,
        filled: 0.7 + 0.3 * wealth,
        ..Row::close(Front::Street)
    };
    for side in Side::BOTH {
        s.row(&main, width, side, row);
    }
    for lane_line in [ring, other] {
        let line: Vec<[f32; 2]> = lane_line.iter().map(|&p| s.out(p)).collect();
        for side in Side::BOTH {
            let row = Row {
                from: 14.0,
                filled: 0.25 + 0.6 * wealth,
                ..Row::open(Front::Edge)
            };
            s.row(&line, lane, side, row);
        }
    }

    // On the court: its middle, a double row down it, and trees.
    s.thing(heart, [0.0, 1.0], 3.6, Use::Centre);
    let pairs = (2 + (deep / 16.0) as usize).min(4);
    for k in 0..pairs {
        let z = middle[1] + deep * (0.9 - 1.8 * (k as f32 + 0.5) / pairs as f32);
        for side in [-1.0, 1.0] {
            let aside = half * if kind == Kind::Avenue { 0.62 } else { 0.5 };
            s.thing([axis + side * aside, z], [-side, 0.0], 1.4, Use::Wayside);
        }
    }
    for k in 0..(2 + (2.0 * wealth) as usize) {
        let (x, z) = (s.roll.near(0.0, 0.8), s.roll.near(0.0, 0.8));
        let at = yard.map_or([axis + x * wide[0], heart[1] + z * wide[1]], |yard| {
            let [x0, z0] = s.seat.frame.own(yard.frame.at);
            [x0 + x * yard.half[0], z0 + z * yard.half[1]]
        });
        // The axis stays open to the eye.
        if (at[0] - axis).abs() > 6.0 {
            let used = if k % 2 == 0 { Use::Market } else { Use::Yard };
            s.thing(at, [0.0, 1.0], 2.0, used);
        }
    }
    s.wayside(&main, width, 14.0);
    s.yards(0.25);
    s.things.truncate(MOST_THINGS);
    s.avenue(&main, width, 9.0);
    for lane_line in [ring, other] {
        let line: Vec<[f32; 2]> = lane_line.iter().map(|&p| s.out(p)).collect();
        s.avenue(&line, lane, 11.0);
    }
    s.gardens(0.3);

    let gate_right = s.roll.side() > 0.0;
    let toward = along(&main, length(&main) * 0.7).0;
    s.done(Arrival {
        at: landing,
        toward,
        layout: Layout::Forecourt,
        gate_right,
    })
}

#[cfg(test)]
mod tests {
    use crate::room::land::trial::{WALKED, recipe, seeds, trial};
    use crate::seeded::{LandKind, PlaceKind};

    /// On every land: halls round a court, a road up to it, the landmark at
    /// the end of a way; twice the same.
    #[test]
    fn a_compound_stands_on_every_land() {
        seeds(|seed| {
            let land = LandKind::ALL[seed as usize % LandKind::ALL.len()];
            let said = recipe(seed, land, PlaceKind::Compound);
            let world = trial(said);
            let mut wrong = world.faults(WALKED, false);
            let halls = world.town.plots.len() + world.town.stands.len();
            if !(6..=60).contains(&halls) || world.town.stands.len() < 2 {
                wrong.push(format!(
                    "{halls} buildings, {} large",
                    world.town.stands.len()
                ));
            }
            if !world.joined() {
                wrong.push("no way to the landmark".into());
            }
            if seed % 20 == 0 {
                let again = trial(said);
                assert_eq!(format!("{:?}", world.town), format!("{:?}", again.town));
            }
            (!wrong.is_empty()).then(|| format!("{land:?}: {wrong:?}"))
        });
    }
}
