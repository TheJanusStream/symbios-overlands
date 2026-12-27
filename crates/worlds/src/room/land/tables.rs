//! Table mountains: tall flat blocks with steep walls, standing apart on a
//! low plain, bridges of land from one to the next. The place lies in the gap
//! between them, at the foot of a long wall, or up on one of the tables, with
//! the others round it across the deep.

use super::{Draft, Land, Perch, Quiet, apart, unit};
use crate::seeded::LandKind;

#[derive(Clone, Copy, PartialEq)]
enum Lie {
    /// On the plain, tables on every side.
    Gap,
    /// At the foot of one long table that shuts the view.
    Wall,
    /// On a table, a bridge to the next.
    Top,
}

/// A table: its middle line and half its width, for the others to keep off.
struct Block {
    ends: [[f32; 2]; 2],
    half: f32,
    over: f32,
}

impl Block {
    fn off(&self, p: [f32; 2]) -> f32 {
        let [a, b] = self.ends;
        let run = [b[0] - a[0], b[1] - a[1]];
        let long = (run[0] * run[0] + run[1] * run[1]).max(1e-3);
        let share = (((p[0] - a[0]) * run[0] + (p[1] - a[1]) * run[1]) / long).clamp(0.0, 1.0);
        apart(p, [a[0] + run[0] * share, a[1] + run[1] * share]) - self.half
    }
}

impl Draft {
    /// A table over the plain: rubble at its foot, its wall, its top, and on
    /// some a smaller block on that.
    fn table(&mut self, ends: [[f32; 2]; 2], half: f32, over: f32) -> Block {
        let (skirt, worn, wall) = (
            self.roll.between(26.0, 44.0),
            self.roll.between(0.3, 0.7),
            self.roll.between(0.24, 0.4),
        );
        let (second, share, slide) = (
            self.roll.chance(0.36),
            self.roll.between(0.42, 0.62),
            self.roll.near(0.0, 0.3),
        );
        self.hill(&ends, half * 1.7, skirt + half * 0.15, over * 0.3);
        self.shelf(
            &ends,
            half * 2.0,
            (over * wall).clamp(9.0, 26.0),
            over,
            worn,
        );
        if second && half > 26.0 {
            let middle = [
                (ends[0][0] + ends[1][0]) * 0.5 + half * slide,
                (ends[0][1] + ends[1][1]) * 0.5 - half * slide,
            ];
            let to = |p: [f32; 2]| {
                [
                    middle[0] + (p[0] - middle[0]) * share,
                    middle[1] + (p[1] - middle[1]) * share,
                ]
            };
            let more = over * self.roll.between(0.18, 0.4);
            self.shelf(
                &[to(ends[0]), to(ends[1])],
                half * 2.0 * share,
                (more * 0.5).clamp(6.0, 14.0),
                over + more,
                worn,
            );
        }
        Block { ends, half, over }
    }

    /// Tables round about, as many of `n` as find room: each clear of the
    /// others, of the place, and of the way the visitor looks.
    fn tables(&mut self, n: usize, high: f32, keep: &[Block], sight: f32) -> Vec<Block> {
        let mut stood: Vec<Block> = Vec::new();
        for k in 0..n {
            let block = self.part(|d| d.one_table(k, n, high, keep, sight, &stood));
            stood.extend(block);
        }
        stood
    }

    /// The `k`th of `n` of them, if it finds room.
    fn one_table(
        &mut self,
        k: usize,
        n: usize,
        high: f32,
        keep: &[Block],
        sight: f32,
        stood: &[Block],
    ) -> Option<Block> {
        let turn = (k as f32 + self.roll.near(0.5, 0.42)) / n as f32 * std::f32::consts::TAU;
        let (half, long) = (self.roll.between(0.0, 1.0), self.roll.between(0.0, 110.0));
        // Few broad ones, many lesser, and spires.
        let half = 11.0 + 52.0 * half * half;
        let lie = turn + self.roll.near(1.57, 0.7);
        let up = high * self.roll.between(0.55, 1.12);
        let far = self.roll.between(0.0, 1.0);
        let long = if half < 20.0 { long * 0.1 } else { long * 0.5 };
        let run = [long * libm::sinf(lie), -long * libm::cosf(lie)];
        // From the farthest it may stand inwards, until it finds room.
        let mut best = None;
        for step in 0..14 {
            let out = 432.0 - half - (step as f32 + far * 3.0) * 17.0;
            let at = [out * libm::sinf(turn), -out * libm::cosf(turn)];
            let ends = [
                [at[0] - run[0], at[1] - run[1]],
                [at[0] + run[0], at[1] + run[1]],
            ];
            let clear = |p: [f32; 2]| {
                keep.iter().all(|b| b.off(p) > half + 34.0)
                    && stood.iter().all(|b| b.off(p) > half + 22.0)
            };
            let inside = ends
                .iter()
                .all(|p| p[0].abs() < 452.0 && p[1].abs() < 452.0);
            // The view on ahead stays open, but for its very end.
            let open = ends
                .iter()
                .all(|p| p[1] > 0.0 || p[1] < -330.0 || p[0].abs() - half > sight);
            if inside && open && clear(at) && clear(ends[0]) && clear(ends[1]) {
                best = Some(ends);
                // Nearer is grander: go on in for the tall ones only.
                if step as f32 * 0.09 > far {
                    break;
                }
            }
        }
        best.map(|ends| self.table(ends, half, up))
    }

    /// A bridge of land from `a` to `b` of the frame, the top of one table
    /// to the top of another.
    fn bridge(&mut self, a: [f32; 2], b: [f32; 2], width: f32, over: [f32; 2]) -> Vec<[f32; 2]> {
        self.span(a, b, width, over);
        self.crossing(a, b, width)
    }

    /// The rock of a bridge, laid before the tables it joins: they cut into
    /// it, and it not into them.
    fn span(&mut self, a: [f32; 2], b: [f32; 2], width: f32, over: [f32; 2]) {
        let low = over[0].min(over[1]);
        // Its sides spread, so that it stands like rock and not like a wall.
        let sides = (low * 0.42).clamp(9.0, 30.0);
        self.shelf(&[a, b], width, sides, low, 0.45);
    }

    /// The way over a bridge.
    fn crossing(&mut self, a: [f32; 2], b: [f32; 2], width: f32) -> Vec<[f32; 2]> {
        let middle = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        // A way over it, up or down from top to top.
        let run = unit([b[0] - a[0], b[1] - a[1]]);
        let on = 17.0;
        let line = [
            [a[0] - run[0] * 5.0, a[1] - run[1] * 5.0],
            [b[0] + run[0] * on, b[1] + run[1] * on],
        ];
        self.lay(
            crate::pds::LandShapeKind::Ramp,
            &line,
            width * 0.7,
            4.0,
            0.0,
        )
        .weathered = crate::pds::types::Fp(0.1);
        vec![line[0], middle, line[1]]
    }
}

pub(super) fn compose(mut d: Draft) -> Land {
    let [hx, hz] = d.needs.place;
    let lie = d.roll.pick(&[Lie::Gap, Lie::Wall, Lie::Top, Lie::Top]);
    let high = d.drama(38.0, 92.0) * d.roll.between(0.9, 1.1);
    let low = d.roll.between(4.0, 7.0);
    let room = d.needs.landmark + 5.0;
    let side = d.roll.side();
    let height = d.roll.between(9.0, 14.0);
    // Dry between them, or a low country of pools and streams.
    let wet = d.roll.between(0.2, 0.42);

    // Low swells on the plain, and a river that winds between the tables.
    d.rolling(2, 200.0);
    d.ranges(6, 0.65);
    let river: Vec<[f32; 2]> = {
        let z = hz + d.roll.between(96.0, 130.0);
        let bow = d.roll.between(20.0, 70.0);
        let at = |x: f32, dz: f32| [side * x, (z + dz).min(440.0)];
        vec![
            at(-450.0, d.roll.near(-120.0, 90.0)),
            at(-260.0, bow),
            at(-90.0, 0.0),
            at(80.0, bow * 0.8),
            at(240.0, -20.0),
            at(330.0, -140.0),
            at(450.0, d.roll.near(-240.0, 90.0)),
        ]
    };
    let broad = d.roll.between(14.0, 28.0);
    d.stream(&river, broad, broad + 24.0);
    let pools = d.roll.count(1, 3);
    for k in 0..3 {
        let (x, z, r) = (
            d.roll.near(0.0, 380.0),
            d.roll.near(0.0, 380.0),
            d.roll.between(40.0, 90.0),
        );
        let deep = d.roll.between(4.0, 7.0);
        d.part(|d| {
            if k < pools {
                d.bay(&[[x, z]], r, 36.0, deep);
            }
        });
    }

    // The place's own ground is kept clear, with the visitor's before it.
    let place = Block {
        ends: [[0.0, -hz - d.head() + hx.min(hz)], [0.0, hz + 34.0]],
        half: hx.max(60.0),
        over: 0.0,
    };
    // And the river runs between the tables, not under them.
    let banks = |keep: &mut Vec<Block>| {
        for pair in river.windows(2) {
            keep.push(Block {
                ends: [pair[0], pair[1]],
                half: broad * 0.5 - 14.0,
                over: 0.0,
            });
        }
    };
    let mut perches = Vec::new();
    let mut ways = Vec::new();
    let mut seats = Vec::new();
    match lie {
        Lie::Gap | Lie::Wall => {
            let mut keep = vec![place];
            banks(&mut keep);
            // What it is known for on a small table of its own, behind it.
            let up = d.drama(12.0, 26.0) * d.roll.between(0.85, 1.15);
            let spot = [
                -side * d.roll.between(0.0, 24.0),
                -hz - 24.0 - d.head() - up * 0.8 - room,
            ];
            if d.needs.perched {
                keep.push(Block {
                    ends: [spot, spot],
                    half: room + 10.0,
                    over: up,
                });
            }
            if lie == Lie::Wall {
                // The long table across the view, its line broken twice.
                let z = (spot[1] - room - d.roll.between(66.0, 90.0)).max(-370.0);
                let half = d.roll.between(48.0, 66.0);
                let line = [
                    [-side * 300.0, z + d.roll.between(0.0, 90.0)],
                    [-side * d.roll.between(60.0, 120.0), z - 14.0],
                    [
                        side * d.roll.between(90.0, 170.0),
                        z - d.roll.between(10.0, 40.0),
                    ],
                ];
                let tall = high * d.roll.between(1.05, 1.25);
                keep.push(d.table([line[0], line[1]], half, tall));
                let next = d.table([line[1], line[2]], half * 1.1, tall * 0.8);
                keep.push(next);
            }
            if lie == Lie::Gap {
                // One stands in the gap's far end, behind what is known.
                let end = [
                    side * d.roll.near(0.0, 40.0),
                    (spot[1] - room - 150.0).max(-385.0),
                ];
                let half = d.roll.between(24.0, 46.0);
                let far = d.part(|d| d.table([end, end], half, high * 1.2));
                keep.push(far);
            }
            let sight = if lie == Lie::Wall { 0.0 } else { 44.0 };
            let n = if lie == Lie::Wall { 6 } else { 7 };
            let stood = d.tables(n, high, &keep, sight);
            // A bridge where two of them stand near and alike.
            let mut bridged = 0;
            for a in 0..stood.len() {
                let b = (a + 1) % stood.len().max(1);
                if a == b || bridged == 2 {
                    continue;
                }
                let (one, other) = (&stood[a], &stood[b]);
                let nearest = |to: &Block, from: &Block| {
                    let mut best = from.ends[0];
                    for p in from.ends {
                        if to.off(p) < to.off(best) {
                            best = p;
                        }
                    }
                    best
                };
                let (p, q) = (nearest(other, one), nearest(one, other));
                let gap = apart(p, q) - one.half - other.half;
                if gap < 120.0 && one.half > 18.0 && other.half > 18.0 {
                    let run = unit([q[0] - p[0], q[1] - p[1]]);
                    let from = [
                        p[0] + run[0] * one.half * 0.9,
                        p[1] + run[1] * one.half * 0.9,
                    ];
                    let to = [
                        q[0] - run[0] * other.half * 0.9,
                        q[1] - run[1] * other.half * 0.9,
                    ];
                    let over = [one.over, other.over];
                    d.bridge(from, to, 15.0, over);
                    bridged += 1;
                }
            }
            let ends = [[0.0, hz + 22.0], [0.0, hz + 24.0]];
            d.shelf(&ends, 74.0, 40.0, low, 0.4);
            seats.push(d.oblong([0.0, 0.0], [hx, hz], 46.0, low));
            if d.needs.perched {
                let foot = [spot[0] * 0.3 + side * 10.0, -hz + 8.0];
                let gate = [spot[0], spot[1] + room * 0.86];
                let line = d.part(|d| {
                    d.hill(&[spot], room * 2.0, 22.0, up * 0.4);
                    d.shelf(&[spot], room * 2.0 + 4.0, 14.0, low + up, 0.4);
                    d.climb(foot, gate, up, side)
                });
                perches.push(Perch {
                    frame: d.frame.sub(spot, [-spot[0], 400.0 - spot[1]]),
                    room,
                    way: d.out(&line),
                });
            }
        }
        Lie::Top => {
            let over = high * 0.86;
            let gap = d.roll.between(34.0, 62.0);
            // The next table on ahead, where the landmark stands or a lookout
            // is, and one more to the side.
            let half = (room + 10.0).max(28.0);
            let ahead = [
                side * d.roll.between(0.0, 30.0),
                -hz - 14.0 - d.head() - gap - half,
            ];
            let rise = d.roll.between(2.0, 9.0);
            let more = d.roll.between(32.0, 50.0);
            let beside = [
                -side * (hx + 16.0 + gap * 0.9 + more),
                d.roll.between(-0.6, 0.1) * hz,
            ];
            let two = d.roll.chance(0.7);
            let mut keep = vec![
                place,
                Block {
                    ends: [ahead, ahead],
                    half,
                    over: over + rise,
                },
            ];
            if two {
                keep.push(Block {
                    ends: [beside, [beside[0], beside[1] - 40.0]],
                    half: more,
                    over,
                });
            }
            banks(&mut keep);
            // What closes the view, higher than the one that is lived on.
            let end = [
                -side * d.roll.between(0.0, 70.0),
                (ahead[1] - half - 120.0).max(-392.0),
            ];
            let broad = d.roll.between(30.0, 52.0);
            if end[1] < ahead[1] - half - broad - 20.0 {
                let far = d.part(|d| d.table([end, end], broad, high * 1.45));
                keep.push(far);
            }
            d.tables(7, high * 1.15, &keep, 60.0);
            // The place's own table, rubble at its foot.
            let run = (hx.max(hz) - hx.min(hz)).max(1.0);
            let line = if hx >= hz {
                [[-run, 10.0], [run, 10.0]]
            } else {
                [[0.0, -run], [0.0, run + 20.0]]
            };
            d.hill(&line, 2.0 * hx.min(hz), 60.0, over * 0.3);
            d.hill(&[ahead], half * 1.6, 44.0, over * 0.34);
            let wall = (over * 0.32).clamp(10.0, 24.0);
            // The bridges: to the next one, and to the one beside.
            let on = [
                [ahead[0] * 0.5, -hz - d.head() - 2.0],
                [ahead[0], ahead[1] + half - 4.0],
            ];
            let off = [
                [-side * (hx + 4.0), beside[1] - 6.0],
                [beside[0] + side * (more - 4.0), beside[1] - 6.0],
            ];
            d.span(on[0], on[1], 15.0, [over, over + rise]);
            d.shelf(&[ahead], half * 2.0, wall, over + rise, 0.45);
            d.part(|d| {
                if two {
                    let ends = [beside, [beside[0], beside[1] - 40.0]];
                    d.hill(&ends, more * 1.6, 44.0, over * 0.34);
                    d.span(off[0], off[1], 13.0, [over, over - rise * 0.6]);
                    d.shelf(&ends, more * 2.0, wall, over - rise * 0.6, 0.55);
                }
            });
            // The visitor's ground reaches out over the plain.
            let ends = [[-10.0, hz + 20.0], [10.0, hz + 20.0]];
            d.shelf(&ends, 72.0, wall, over, 0.4);
            seats.push(d.oblong([0.0, 0.0], [hx, hz], wall, over));
            let line = d.crossing(on[0], on[1], 15.0);
            let way = d.out(&line);
            if d.needs.perched {
                perches.push(Perch {
                    frame: d.frame.sub(ahead, [-ahead[0], 400.0 - ahead[1]]),
                    room,
                    way,
                });
            } else {
                ways.push(way);
            }
            if two {
                let line = d.crossing(off[0], off[1], 13.0);
                ways.push(d.out(&line));
            }
            // And the long way down to the plain, on a spur of its own.
            let long = (over - low) / 0.25;
            let from = [side * (hx - 6.0), hz * 0.35];
            let to = [
                side * (hx + 0.62 * long).min(400.0),
                (hz * 0.35 + 0.78 * long).min(410.0),
            ];
            d.platform(&[to], 34.0, 36.0, low);
            let line = d.climb(from, to, over - low, side);
            ways.push(d.out(&line));
        }
    }
    let quiet = Quiet {
        height,
        swells: d.roll.between(1.8, 3.0),
        sea: height * wet,
    };
    let mut land = d.done(LandKind::Tables, quiet, height + high * 1.2, seats, perches);
    land.ways = ways;
    land
}

#[cfg(test)]
mod tests {
    use super::super::trial::{WALKED, place_on, recipe, seeds, trial};
    use super::*;

    /// Whatever stands on it, its ground is level and dry and its ways are
    /// walked.
    #[test]
    fn every_place_stands_on_it() {
        seeds(|seed| {
            let place = place_on(LandKind::Tables, seed);
            let world = trial(recipe(seed, LandKind::Tables, place));
            let mut wrong = world.faults(WALKED, true);
            let seat = world.land.seats[0];
            let ground = world
                .laid_on()
                .footprint(seat.frame.at, seat.half[0].min(seat.half[1]) * 0.8);
            if ground.relief > 1.5 || ground.above_water < 3.0 {
                wrong.push(format!("the seat: {ground:?}"));
            }
            (!wrong.is_empty()).then(|| format!("{place:?}: {wrong:?}"))
        });
    }
}
