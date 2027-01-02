//! Where one can go about a home, and the ways there (#2160).
//!
//! The ground round a piece of inhabitants is read once, a cell a step wide at a
//! time, off what stands in the world and not off its record: so it holds for a
//! seeded world, for one an owner has built, and for whatever grew there. A cell is
//! open where a body of their size stands clear of every static solid, on ground
//! that is not a wall, and dry - or for a swimmer, wet. A way is the shortest over
//! open cells, drawn straight wherever nothing stands between.
//!
//! Every visitor reads the same ground, so everybody's ways are the same. A cell on
//! the edge of being one or the other may differ between two machines; then two
//! visitors see one sheep take the other side of a bush, and it is where both see it
//! again once it has arrived.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use bevy::prelude::*;

/// The most cells from home to the edge of the ground that is read, each way.
const REACH: usize = 40;

/// The least a cell is wide (m).
const CELL: f32 = 1.0;

/// The highest one steps up or down from a cell to the next, for each metre of
/// theirs, before the piece's own steps are looked at.
const STEEPEST: f32 = 0.8;

/// How much higher than the land a floor is that is built on it (m).
pub(super) const BUILT: f32 = 0.02;

/// How much farther a step off a path counts than one along it: people keep to the
/// paths where there are any, and cut a corner.
const OFF_PATH: f32 = 1.7;

/// What the survey asks of the world at one place: how high one stands there, and on
/// what; nothing where one cannot be.
pub(super) type Stand = Option<(f32, On)>;

/// What somebody stands on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum On {
    #[default]
    Land,
    /// A street, a lane, a square: people keep to those.
    Path,
    /// The water, for one who floats.
    Water,
}

/// The ground about a home.
#[derive(Clone, Debug)]
pub(super) struct Ways {
    pub(super) home: Vec2,
    /// Cells from the middle to the edge, and how wide each is (m).
    reach: usize,
    cell: f32,
    /// How high one stands in each cell; not a number where nobody does.
    floor: Vec<f32>,
    on: Vec<On>,
    /// Which open cells hang together with home: the others are nowhere to go.
    joined: Vec<bool>,
}

/// A survey under way, some cells a frame.
#[derive(Debug)]
pub(super) struct Survey {
    ways: Ways,
    next: usize,
}

impl Survey {
    /// The ground within `roam` metres of `home`.
    pub(super) fn begin(home: Vec2, roam: f32) -> Self {
        let cell = (roam / REACH as f32).max(CELL);
        let reach = ((roam / cell).ceil() as usize).clamp(2, REACH);
        let cells = (2 * reach + 1) * (2 * reach + 1);
        Self {
            ways: Ways {
                home,
                reach,
                cell,
                floor: vec![f32::NAN; cells],
                on: vec![On::Land; cells],
                joined: vec![false; cells],
            },
            next: 0,
        }
    }

    /// Reads up to `cells` more with `stand`; whether that was all.
    pub(super) fn go_on(&mut self, cells: usize, mut stand: impl FnMut(Vec2) -> Stand) -> bool {
        let last = self.ways.floor.len();
        let until = (self.next + cells).min(last);
        for at in self.next..until {
            let place = self.ways.middle_of(at);
            // A round of ground, as they roam: the corners stay shut.
            if place.distance(self.ways.home) > (self.ways.reach as f32 + 0.5) * self.ways.cell {
                continue;
            }
            if let Some((floor, on)) = stand(place) {
                self.ways.floor[at] = floor;
                self.ways.on[at] = on;
            }
        }
        self.next = until;
        until == last
    }

    /// The ground read, as far as it hangs together with home; none where home has no
    /// open cell near it.
    pub(super) fn done(mut self) -> Option<Ways> {
        let start = self.ways.nearest_open(self.ways.home)?;
        let mut open = vec![start];
        self.ways.joined[start] = true;
        while let Some(at) = open.pop() {
            let beside: Vec<usize> = self.ways.beside(at).map(|(next, _)| next).collect();
            for next in beside {
                if !self.ways.joined[next] {
                    self.ways.joined[next] = true;
                    open.push(next);
                }
            }
        }
        Some(self.ways)
    }
}

impl Ways {
    fn side(&self) -> usize {
        2 * self.reach + 1
    }

    fn middle_of(&self, at: usize) -> Vec2 {
        let side = self.side();
        let from = |k: usize| (k as f32 - self.reach as f32) * self.cell;
        self.home + Vec2::new(from(at % side), from(at / side))
    }

    fn cell_at(&self, place: Vec2) -> Option<usize> {
        let k = ((place - self.home) / self.cell).round() + Vec2::splat(self.reach as f32);
        let side = self.side() as f32;
        (k.x >= 0.0 && k.y >= 0.0 && k.x < side && k.y < side)
            .then(|| k.y as usize * self.side() + k.x as usize)
    }

    fn is_open(&self, at: usize) -> bool {
        !self.floor[at].is_nan()
    }

    /// The open cell nearest `place`, within a few of it.
    fn nearest_open(&self, place: Vec2) -> Option<usize> {
        self.nearest(place, 6.0 * self.cell, |at| self.is_open(at))
    }

    fn nearest(&self, place: Vec2, within: f32, wanted: impl Fn(usize) -> bool) -> Option<usize> {
        (0..self.floor.len())
            .filter(|&at| wanted(at))
            .map(|at| (self.middle_of(at).distance_squared(place), at))
            .filter(|(far, _)| *far <= within * within)
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .map(|(_, at)| at)
    }

    /// The cells one steps to from `at`, and how far that is.
    fn beside(&self, at: usize) -> impl Iterator<Item = (usize, f32)> + '_ {
        let side = self.side() as isize;
        let (x, z) = ((at as isize) % side, (at as isize) / side);
        let open = move |dx: isize, dz: isize| {
            let (x, z) = (x + dx, z + dz);
            (0..side).contains(&x).then_some(())?;
            (0..side).contains(&z).then_some(())?;
            let next = (z * side + x) as usize;
            let far = ((dx * dx + dz * dz) as f32).sqrt() * self.cell;
            let up = (self.floor[next] - self.floor[at]).abs();
            // Not a number is more than any: a shut cell is not stepped to.
            (up <= STEEPEST * far).then_some((next, far))
        };
        const ROUND: [(isize, isize); 8] = [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ];
        ROUND.into_iter().filter_map(move |(dx, dz)| {
            // Past a corner only where both cells beside it are open.
            if dx != 0 && dz != 0 {
                open(dx, 0)?;
                open(0, dz)?;
            }
            open(dx, dz)
        })
    }

    /// How high one stands at `place`: between the cells about it, or the nearest.
    pub(super) fn floor_at(&self, place: Vec2) -> Option<f32> {
        let at = (place - self.home) / self.cell + Vec2::splat(self.reach as f32);
        let (low, part) = (at.floor(), at - at.floor());
        let read = |dx: f32, dz: f32| {
            let k = low + Vec2::new(dx, dz);
            let side = self.side() as f32;
            (k.x >= 0.0 && k.y >= 0.0 && k.x < side && k.y < side)
                .then(|| self.floor[k.y as usize * self.side() + k.x as usize])
                .filter(|floor| !floor.is_nan())
        };
        let four = [
            (read(0.0, 0.0), (1.0 - part.x) * (1.0 - part.y)),
            (read(1.0, 0.0), part.x * (1.0 - part.y)),
            (read(0.0, 1.0), (1.0 - part.x) * part.y),
            (read(1.0, 1.0), part.x * part.y),
        ];
        let (sum, all) = four
            .into_iter()
            .filter_map(|(floor, share)| floor.map(|floor| (floor * share, share)))
            .fold((0.0, 0.0), |sum, own| (sum.0 + own.0, sum.1 + own.1));
        (all > 1e-3).then_some(sum / all)
    }

    /// How high one stands at `place` where that is on something built, however
    /// low: a house's floor, a quay, a step. `land` is how high the land is, which
    /// they stand on everywhere else and which the cells follow only roughly.
    pub(super) fn built_at(&self, place: Vec2, land: impl Fn(Vec2) -> f32) -> Option<f32> {
        let from = ((place - self.home) / self.cell + Vec2::splat(self.reach as f32)).floor();
        let side = self.side() as f32;
        let built = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]
            .into_iter()
            .map(|(dx, dz)| from + Vec2::new(dx, dz))
            .filter(|k| k.x >= 0.0 && k.y >= 0.0 && k.x < side && k.y < side)
            .map(|k| k.y as usize * self.side() + k.x as usize)
            // A cell without a floor is none, and not a number.
            .any(|at| {
                self.on[at] != On::Water && self.floor[at] > land(self.middle_of(at)) + BUILT
            });
        built.then(|| self.floor_at(place)).flatten()
    }

    /// How high the water stands at `place`, where one floats there.
    pub(super) fn water_at(&self, place: Vec2) -> Option<f32> {
        self.cell_at(place)
            .filter(|&at| self.on[at] == On::Water)
            .map(|at| self.floor[at])
    }

    /// Whether somebody could be at `place` and get home from there.
    pub(super) fn holds(&self, place: Vec2) -> bool {
        self.cell_at(place).is_some_and(|at| self.joined[at])
    }

    /// The place nearest `place` where somebody can be, and get home from.
    pub(super) fn near(&self, place: Vec2) -> Option<Vec2> {
        if self.holds(place) {
            return Some(place);
        }
        self.nearest(place, f32::MAX, |at| self.joined[at])
            .map(|at| self.middle_of(at))
    }

    /// Whether one walks straight from `from` to `to` over nothing but open cells.
    pub(super) fn is_clear(&self, from: Vec2, to: Vec2) -> bool {
        let steps = (from.distance(to) / (self.cell * 0.5)).ceil().max(1.0);
        let mut last: Option<usize> = None;
        (0..=steps as usize).all(|k| {
            let Some(at) = self.cell_at(from.lerp(to, k as f32 / steps)) else {
                return false;
            };
            let level = last.is_none_or(|last| {
                (self.floor[at] - self.floor[last]).abs() <= STEEPEST * 1.5 * self.cell
            });
            last = Some(at);
            self.is_open(at) && level
        })
    }

    /// The way from `from` to `to`, its first point `from` and its last the nearest to
    /// `to` that can be reached; straight where one can go straight. `paths` is
    /// whether they keep to the paths.
    pub(super) fn way(&self, from: Vec2, to: Vec2, paths: bool) -> Vec<Vec2> {
        let Some(to) = self.near(to) else {
            return vec![from];
        };
        if !paths && self.is_clear(from, to) {
            return vec![from, to];
        }
        let (Some(start), Some(end)) = (
            self.nearest(from, f32::MAX, |at| self.joined[at]),
            self.cell_at(to),
        ) else {
            return vec![from];
        };
        let Some(cells) = self.cells_between(start, end, paths) else {
            return vec![from];
        };
        // Straight past every point one can see over, along the path if they keep to it.
        let mut way = vec![from];
        let mut points: Vec<Vec2> = cells.into_iter().map(|at| self.middle_of(at)).collect();
        if let Some(last) = points.last_mut() {
            *last = to;
        }
        let mut at = 0;
        while at < points.len() {
            let here = way[way.len() - 1];
            let far = (at..points.len())
                .rev()
                .find(|&k| (!paths || k - at <= 3) && self.is_clear(here, points[k]))
                .unwrap_or(at);
            way.push(points[far]);
            at = far + 1;
        }
        way
    }

    /// The cells of the shortest way, both ends with it.
    fn cells_between(&self, start: usize, end: usize, paths: bool) -> Option<Vec<usize>> {
        let mut far = vec![f32::INFINITY; self.floor.len()];
        let mut back = vec![usize::MAX; self.floor.len()];
        let mut open = BinaryHeap::new();
        far[start] = 0.0;
        // Ordered by whole millimetres, so that two as far go by their place in the
        // list and not by a rounding.
        let whole = |metres: f32| (metres * 1000.0) as u64;
        let left = |at: usize| self.middle_of(at).distance(self.middle_of(end));
        open.push(Reverse((whole(left(start)), start)));
        while let Some(Reverse((_, at))) = open.pop() {
            if at == end {
                let mut way = vec![end];
                while way[way.len() - 1] != start {
                    way.push(back[way[way.len() - 1]]);
                }
                way.reverse();
                return Some(way);
            }
            for (next, step) in self.beside(at) {
                let dear = if paths && self.on[next] != On::Path {
                    OFF_PATH
                } else {
                    1.0
                };
                let own = far[at] + step * dear;
                if own < far[next] - 1e-4 {
                    far[next] = own;
                    back[next] = at;
                    open.push(Reverse((whole(own + left(next)), next)));
                }
            }
        }
        None
    }

    /// Places worth going to, at most `most`: apart from each other, on a path before
    /// others for whoever keeps to them, home the first. `pick` says for the number of
    /// each cell how much one would like to be there: the number is the same on every
    /// machine, where the last digit of a place may not be.
    pub(super) fn spots(
        &self,
        most: usize,
        paths: bool,
        mut pick: impl FnMut(usize) -> f32,
    ) -> Vec<Vec2> {
        let mut liked: Vec<(f32, usize)> = (0..self.floor.len())
            .filter(|&at| self.joined[at])
            .map(|at| {
                let on = if paths && self.on[at] == On::Path {
                    1.0
                } else {
                    0.0
                };
                (on + pick(at), at)
            })
            .collect();
        liked.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut spots: Vec<Vec2> = self.near(self.home).into_iter().collect();
        let mut apart = self.reach as f32 * self.cell * 0.55;
        while spots.len() < most && apart > self.cell {
            for &(_, at) in &liked {
                let place = self.middle_of(at);
                if spots.len() < most && spots.iter().all(|spot| spot.distance(place) >= apart) {
                    spots.push(place);
                }
            }
            apart *= 0.7;
        }
        spots
    }
}

/// How long a way is (m).
pub(super) fn length(way: &[Vec2]) -> f32 {
    way.windows(2).map(|two| two[0].distance(two[1])).sum()
}

/// The place `far` metres along a way, and which way it goes there; its end past it.
pub(super) fn along(way: &[Vec2], mut far: f32) -> (Vec2, Option<Vec2>) {
    for two in way.windows(2) {
        let long = two[0].distance(two[1]);
        if far <= long && long > 0.0 {
            return (
                two[0].lerp(two[1], far.max(0.0) / long),
                Some((two[1] - two[0]) / long),
            );
        }
        far -= long;
    }
    (way.last().copied().unwrap_or_default(), None)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Level ground with a wall across it at x = 4, open past z = 6.
    fn yard(roam: f32) -> Ways {
        let mut survey = Survey::begin(Vec2::ZERO, roam);
        while !survey.go_on(97, |at| {
            let wall = (at.x - 4.0).abs() < 0.8 && at.y < 6.0;
            (!wall).then_some((0.0, if at.y.abs() < 0.6 { On::Path } else { On::Land }))
        }) {}
        survey.done().expect("home is open")
    }

    /// A way goes round what stands between, ends where it was asked to and is no
    /// longer than it has to be; one with nothing between is straight.
    #[test]
    fn a_way_goes_round_a_wall() {
        let yard = yard(12.0);
        let way = yard.way(Vec2::ZERO, Vec2::new(8.0, 0.0), false);
        assert!(way.windows(2).all(|two| yard.is_clear(two[0], two[1])));
        assert_eq!(way[way.len() - 1], Vec2::new(8.0, 0.0));
        let long = length(&way);
        assert!((14.0..18.0).contains(&long), "{long} m: {way:?}");
        let straight = yard.way(Vec2::ZERO, Vec2::new(-7.0, 3.0), false);
        assert_eq!(straight, [Vec2::ZERO, Vec2::new(-7.0, 3.0)]);
    }

    /// Whoever keeps to the paths goes along one that is a little farther.
    #[test]
    fn people_keep_to_the_path() {
        let yard = yard(12.0);
        let (from, to) = (Vec2::new(-9.0, 2.0), Vec2::new(2.0, 2.0));
        let on = |way: &[Vec2]| {
            (0..=22)
                .filter(|k| along(way, *k as f32 * 0.5).0.y.abs() < 1.1)
                .count()
        };
        assert_eq!(on(&yard.way(from, to, false)), 0);
        assert!(on(&yard.way(from, to, true)) > 8);
    }

    /// Who keeps a house stands on its floor, however low it is, and on the land
    /// outside, also where that is steep and the cells only follow it roughly.
    #[test]
    fn one_stands_on_a_low_floor_and_not_in_it() {
        let land = |at: Vec2| at.x * 0.3;
        let mut survey = Survey::begin(Vec2::ZERO, 12.0);
        // A floor 6 m wide, 0.17 m over the highest land under it; a pond behind.
        while !survey.go_on(50, |at| {
            Some(if at.x.abs() < 3.0 && at.y.abs() < 3.0 {
                (0.9 + 0.17, On::Path)
            } else if at.y > 6.0 {
                (land(at) + 0.2, On::Water)
            } else {
                (land(at), On::Land)
            })
        }) {}
        let ways = survey.done().expect("open");
        for x in [-1.9f32, 0.0, 0.4, 1.9] {
            let floor = ways.built_at(Vec2::new(x, 0.3), land).expect("built");
            assert!((floor - 1.07).abs() < 1e-3, "{x}: {floor}");
        }
        for at in [[7.3f32, 0.2], [-6.5, 1.5], [0.0, 9.0]] {
            assert_eq!(ways.built_at(Vec2::from(at), land), None, "{at:?}");
        }
    }

    /// Nobody is sent where there is no way to, nor off the ground that was read; the
    /// spots lie apart, home first.
    #[test]
    fn spots_are_apart_and_can_be_reached() {
        let mut survey = Survey::begin(Vec2::new(100.0, -40.0), 10.0);
        // Water all round but for a causeway that ends in a wall; an island beyond.
        while !survey.go_on(50, |at| {
            let at = at - Vec2::new(100.0, -40.0);
            (at.x < 5.0 || at.x > 7.0).then_some((at.x * 0.1, On::Land))
        }) {}
        let ways = survey.done().expect("open");
        let spots = ways.spots(6, false, |at| at as f32);
        assert!(spots.len() == 6 && spots[0].distance(Vec2::new(100.0, -40.0)) < 0.1);
        assert!(
            spots.iter().all(|spot| spot.x < 105.0 && ways.holds(*spot)),
            "{spots:?}"
        );
        assert!(!ways.holds(Vec2::new(109.0, -40.0)));
        let near = ways.near(Vec2::new(109.0, -40.0)).expect("some place");
        assert!(ways.holds(near));
        let floor = ways.floor_at(Vec2::new(102.5, -40.0)).expect("open ground");
        assert!((floor - 0.25).abs() < 1e-3, "{floor}");
        // A home in the water with no ground near is no home.
        let mut lost = Survey::begin(Vec2::ZERO, 10.0);
        while !lost.go_on(500, |_| None) {}
        assert!(lost.done().is_none());
    }
}
