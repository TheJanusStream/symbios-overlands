//! The arrival from outside (#2116): every other world is first seen whole,
//! the place in its land, from its road or from a height near it. A plan's
//! own arrival is in the midst of it, where the houses hide the mountains.
//!
//! [`Site::outlook`] reads the ground round the place for the best spot:
//! gentle and dry, clear of everything built, with a way in that can be
//! walked; and judges what is seen from it - the roofs, the landmark, the
//! ground that rises behind them, the water beside them. From ground no
//! higher than the place its first row of houses hides all of that, and the
//! visitor's own meadow is half of the picture: where there is no height to
//! look from and there is room for one, a [`Brow`] is raised for them.

use super::{Arrival, Frame, PlaceKind, Side, Site, Street, Use, along, length};
use crate::pds::types::Fp;
use crate::pds::{LandShapeKind, ShapedPiece};
use crate::room::land::{apart, unit};
use crate::room::layout::Layout;
use crate::room::paths::off_segment;
use crate::room::viewpoint::CORRIDOR_HALF;
use crate::seeded::BiomeArchetype;

/// Of a hundred places of a kind, how many are looked at from outside where
/// their land has a spot for it. The most are: what a street shows is one
/// step further on, and the land is never seen again as at first.
const FROM_OUTSIDE: f32 = 0.62;

/// A harbour front has arrivals of its own that show its water.
const HARBOUR: f32 = 0.4;

/// How far off the nearest house such a spot lies (m), at the least and at
/// the most, and past what it costs the picture.
const OFF: [f32; 3] = [26.0, 150.0, 46.0];

/// How high over the ground the arrival camera looks from (m).
const EYE: f32 = 4.2;

/// How high a roof stands for what is seen of it (m).
const ROOF: f32 = 7.0;

/// How many of the best few hundred spots are looked at closely.
const CLOSELY: usize = 120;

/// What a picture has to be worth; less, and the plan's own arrival in the
/// midst of the place is the better one.
const WORTH: f32 = 1.9;

/// How many of a hundred who see a place in the country from outside stand
/// under trees.
const WOODED: f32 = 0.2;

/// How far one sees well in `biome` (m): what stands farther off is a shadow
/// in its haze.
pub(super) fn sight(biome: BiomeArchetype) -> f32 {
    use BiomeArchetype::*;
    match biome {
        Wetland | Jungle => 130.0,
        Coastal | TemperateForest | Volcanic | Boreal => 210.0,
        _ => 270.0,
    }
}

/// How far the ground is read for what rises behind the place (m).
const FAR: f32 = 520.0;

/// How wide the way in is (m).
const WAY_IN: f32 = 2.8;

/// The steepest a way up a brow or over its foot is (rise over run).
const STEEPEST: f32 = 0.4;

/// How wide the spot is that a visitor stands on (m).
const YARD: f32 = 4.6;

/// How far apart the lights beside the way in stand, and how many there are
/// at the most: in pairs before a town, one after the other in the country.
const LIGHTS: (f32, usize) = (10.0, 12);
const FEW_LIGHTS: (f32, usize) = (13.0, 5);

/// How near ahead of a visitor the first light stands (m): any nearer a
/// lamp is as tall as the mountain behind it, and farther off a lantern sinks
/// behind the edge of the height they stand on.
const FIRST_LIGHT: f32 = 6.5;

/// A rise in the ground made for the visitor alone, its top level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Brow {
    /// Where the visitor stands, near its fore edge, and the way they look.
    at: [f32; 2],
    way: [f32; 2],
    /// How high it is (m).
    up: f32,
    /// How far before the visitor's feet its top ends (m).
    fore: f32,
}

impl Brow {
    /// How high one may be (m), the ones tried.
    const HEIGHTS: [f32; 3] = [8.0, 11.5, 15.0];
    /// The radius of its level top (m).
    const TOP: f32 = 9.0;

    /// How far its sides run out from its top (m): at their steepest they
    /// rise by [`STEEPEST`] less what the land itself may.
    fn sides(up: f32) -> f32 {
        up * 3.8 + 3.0
    }

    /// How far off its middle nothing that is built may stand (m): what is
    /// left of it there is a hand's breadth.
    fn clear(up: f32) -> f32 {
        Self::TOP + Self::sides(up) * 0.9
    }

    /// The line its top lies along: more of it behind the visitor, where the
    /// gate stands and the eye is, than before their feet.
    fn line(at: [f32; 2], way: [f32; 2], fore: f32) -> [[f32; 2]; 2] {
        [-8.0, fore - Self::TOP].map(|out| [at[0] + way[0] * out, at[1] + way[1] * out])
    }

    /// How far before the visitor's feet its top ends under `layout`: as near
    /// as may be, for the rest of the picture is what they came for - but the
    /// monument and the gate stand on it where they are ahead.
    fn fore(layout: Layout) -> f32 {
        if layout == Layout::Rise { 4.5 } else { 9.0 }
    }

    /// How much higher it makes the ground at `p` (m).
    fn height(&self, p: [f32; 2]) -> f32 {
        let [a, b] = Self::line(self.at, self.way, self.fore);
        let out = (off_segment(p, a, b) - Self::TOP) / Self::sides(self.up);
        let out = out.clamp(0.0, 1.0);
        self.up * (1.0 - out * out * (3.0 - 2.0 * out))
    }

    /// It as shapes on the land.
    pub fn shapes(&self) -> [ShapedPiece; 2] {
        let shape = |kind, width: f32, sides: f32, height: f32, weathered: f32| {
            let mut shape = ShapedPiece::new(kind, Self::line(self.at, self.way, self.fore));
            shape.width = Fp(width);
            shape.sides = Fp(sides);
            shape.height = Fp(height);
            shape.weathered = Fp(weathered);
            shape.seed = (self.at[0].abs() * 8.0) as u32;
            shape.seeded = true;
            shape
        };
        [
            shape(
                LandShapeKind::Hill,
                Self::TOP * 2.0,
                Self::sides(self.up),
                self.up,
                // Weathered it would be a crag with a saddle in it.
                0.0,
            ),
            shape(LandShapeKind::Level, Self::TOP * 2.0 - 2.0, 5.0, 0.0, 0.0),
        ]
    }
}

/// The way a visitor from outside goes on, from where they land.
#[derive(Clone, Debug, Default)]
pub(super) struct WayIn {
    line: Vec<[f32; 2]>,
    width: f32,
}

/// A spot and what speaks for it.
#[derive(Clone, Copy)]
struct Spot {
    at: [f32; 2],
    toward: [f32; 2],
    /// How far over the place it lies (m), its brow with it.
    over: f32,
    /// How high a brow it wants; none where that is nought (m).
    brow: f32,
    score: f32,
}

impl Site<'_> {
    /// An arrival outside the place, and its way in, where the seed says so
    /// and the land has a spot for it; the way is laid already.
    pub(super) fn outlook(&mut self) -> Option<(Arrival, WayIn)> {
        let often = match self.place {
            PlaceKind::HarbourFront => HARBOUR,
            _ => FROM_OUTSIDE,
        };
        let (says, turn, right, kind) = (
            self.roll.unit(),
            self.roll.unit() * std::f32::consts::TAU,
            self.roll.chance(0.5),
            self.roll.unit(),
        );
        if says >= often {
            return None;
        }
        // From which side is the seed's word as well, as far as it can be.
        let side = [libm::sinf(turn), libm::cosf(turn)];
        let built = self.built();
        let middle = middle(&built)?;
        // In the country one may come out from under trees, near by and on
        // the ground as it is.
        let wooded = self.in_the_country() && kind < WOODED;
        let mut spots = self.spots(&built, middle, side);
        if wooded {
            spots.retain(|spot| spot.brow == 0.0);
        }
        spots.sort_by(|a, b| b.score.total_cmp(&a.score));
        spots.truncate(CLOSELY);
        for spot in &mut spots {
            spot.score += self.shown(spot, &built);
        }
        spots.sort_by(|a, b| b.score.total_cmp(&a.score));
        let worth = if wooded { WORTH - 0.5 } else { WORTH };
        for spot in spots.iter().filter(|spot| spot.score > worth) {
            let way = unit([spot.toward[0] - spot.at[0], spot.toward[1] - spot.at[1]]);
            let water = self.water_beside(spot.at, way);
            let layout = match kind {
                _ if wooded => Layout::Grove,
                _ if water && spot.brow == 0.0 && kind < 0.6 => Layout::Shore,
                k if spot.over > 5.0 && k < 0.68 => Layout::Rise,
                k if spot.over > 5.0 && k < 0.84 => Layout::Foot,
                _ => Layout::Forecourt,
            };
            let Some((gate_right, way_in)) = [right, !right]
                .into_iter()
                .filter(|&right| self.has_room(spot.at, way, layout, right))
                .filter(|&right| layout != Layout::Grove || self.has_shade(spot.at, way, right))
                .find_map(|right| Some((right, self.way_in(spot.at, way, layout, right)?)))
            else {
                continue;
            };
            let brow = Brow {
                at: spot.at,
                way,
                up: spot.brow,
                fore: Brow::fore(layout),
            };
            if spot.brow > 0.0 && !self.gentle(&brow, &way_in) {
                continue;
            }
            let leads = if way_in.len() > 1 {
                WayIn {
                    line: way_in.clone(),
                    width: WAY_IN,
                }
            } else {
                self.road_on(spot.at, way)
            };
            if way_in.len() > 1 {
                let off = |at: [f32; 2]| {
                    way_in
                        .windows(2)
                        .map(|run| off_segment(at, run[0], run[1]))
                        .fold(f32::MAX, f32::min)
                };
                self.things.retain(|thing| {
                    off(thing.stand.frame.at) > thing.stand.room.max(1.0) + WAY_IN * 0.5
                });
                self.trees.retain(|&(tree, _)| off(tree) > WAY_IN);
                self.way(way_in, WAY_IN, false);
            }
            if spot.brow > 0.0 {
                self.raise(brow);
            }
            // Room to stand on: a trodden spot, or a paved one before a town,
            // where no grass stands in the picture.
            let yard = [-6.5, 0.5].map(|out| {
                let [x, z] = way;
                [spot.at[0] + x * out, spot.at[1] + z * out]
            });
            let paved = !self.in_the_country();
            // Painted no wider than a trodden one, however far a theme paves.
            let apron = if paved { self.style.look.apron } else { 0.0 };
            let width = (YARD - 2.0 * apron).max(1.6);
            self.way(yard.to_vec(), width, paved);
            // And no tree of the place's before their eyes.
            self.trees.retain(|&(tree, _)| {
                let (x, z) = (tree[0] - spot.at[0], tree[1] - spot.at[1]);
                let (ahead, aside) = (x * way[0] + z * way[1], x * way[1] - z * way[0]);
                !(-12.0..45.0).contains(&ahead) || aside.abs() > 7.0 + 0.5 * ahead.max(0.0)
            });
            let arrival = Arrival {
                at: spot.at,
                toward: spot.toward,
                layout,
                gate_right,
            };
            return Some((arrival, leads));
        }
        None
    }

    /// Whether hardly anything small stands before a visitor at `arrival`: on
    /// a broad square, or a street without a lamp.
    pub(super) fn bare(&self, arrival: &Arrival) -> bool {
        let way = arrival.way();
        let before = self.things.iter().filter(|thing| {
            let [x, z] = [0, 1].map(|k| thing.stand.frame.at[k] - arrival.at[k]);
            let (ahead, aside) = (x * way[0] + z * way[1], x * way[1] - z * way[0]);
            (7.5..32.0).contains(&ahead) && aside.abs() < 4.0 + 0.6 * ahead
        });
        before.count() < 3
    }

    /// The road a visitor at `arrival` stands on - or, where there is none,
    /// the way they look, as wide as a lane.
    pub(super) fn road_ahead(&self, arrival: &Arrival) -> WayIn {
        let way = arrival.way();
        let road = self.road_on(arrival.at, way);
        if length(&road.line) > 20.0 {
            return road;
        }
        let end = [0, 1].map(|k| arrival.at[k] + way[k] * 34.0);
        WayIn {
            line: vec![arrival.at, end],
            width: WAY_IN,
        }
    }

    /// The road a visitor stands on at `at`, from there on the way they look.
    fn road_on(&self, at: [f32; 2], way: [f32; 2]) -> WayIn {
        let near = |street: &&Street| {
            let mut runs = street.line.windows(2);
            runs.any(|run| off_segment(at, run[0], run[1]) < 3.0)
        };
        let Some(road) = self.streets.iter().find(near) else {
            return WayIn::default();
        };
        let steps = (length(&road.line) / 4.0) as usize;
        let mut line: Vec<_> = (0..=steps)
            .map(|k| along(&road.line, k as f32 * 4.0).0)
            .collect();
        let here = (0..line.len())
            .min_by(|&a, &b| apart(line[a], at).total_cmp(&apart(line[b], at)))
            .unwrap_or(0);
        let ahead = |p: [f32; 2]| (p[0] - at[0]) * way[0] + (p[1] - at[1]) * way[1];
        if ahead(line[line.len() - 1]) >= ahead(line[0]) {
            line.drain(..here);
        } else {
            line.truncate(here + 1);
            line.reverse();
        }
        WayIn {
            line,
            width: road.width,
        }
    }

    /// Sets out what is near a visitor who sees the place from outside, or
    /// from a bare spot in the midst of it (#2123): lights beside the way in,
    /// so that a line leads the eye from their feet to the first houses; and
    /// where the gate is behind them, something of the people's own and a tree
    /// at the picture's edge, or the half of it below the roofs would be bare
    /// ground.
    pub(super) fn welcome(&mut self, arrival: &Arrival, leads: &WayIn) {
        let way = arrival.way();
        let stands = arrival
            .layout
            .stands(arrival.at, way, arrival.gate_right, &self.style.court)
            .all();
        // In none of them, nor between one and the eye.
        let clear = |at: [f32; 2], room: f32| {
            let mut stands = stands.iter();
            stands.all(|&(stand, clear)| {
                apart(stand, at) > clear + room + 0.6
                    && off_segment(at, arrival.at, stand) > room + 0.3
            })
        };
        // On the gate's side of the view, or across from it.
        let spot = |ahead: f32, aside: f32| {
            let aside = if arrival.gate_right { aside } else { -aside };
            [
                arrival.at[0] + way[0] * ahead - way[1] * aside,
                arrival.at[1] + way[1] * ahead + way[0] * aside,
            ]
        };
        let open = matches!(arrival.layout, Layout::Rise | Layout::Foot);
        let (leafy, far, wide, size) = (
            self.roll.chance(0.65),
            self.roll.between(8.0, 14.0),
            self.roll.between(10.5, 13.0),
            self.roll.between(0.75, 1.0),
        );
        if open {
            // Turned to the visitor, as they were left there.
            let things = [
                (spot(9.0, 6.4), 2.2, Use::Yard),
                (spot(13.5, 5.6), 1.0, Use::Seat),
            ];
            for (at, room, used) in things {
                if clear(at, room) {
                    let to = [arrival.at[0] - at[0], arrival.at[1] - at[1]];
                    self.thing_at(Frame::new(at, to), room, used);
                }
            }
        }
        let landmark = self.shown_landmark();
        let edge = spot(far, if open { wide } else { -wide });
        if leafy
            && arrival.layout != Layout::Shore
            && clear(edge, 2.5)
            && off_segment(edge, arrival.at, landmark) > 7.0
        {
            self.tree(edge, size);
        }
        let pairs = !self.in_the_country();
        let (stride, most) = if pairs { LIGHTS } else { FEW_LIGHTS };
        let end = length(&leads.line);
        let (mut out, mut left) = (FIRST_LIGHT, most);
        let mut side = Side::BOTH[usize::from(arrival.gate_right != open)];
        while out < end - 2.0 && left > 0 {
            let (at, run) = along(&leads.line, out);
            let sides = [side, side.other()];
            for side in &sides[..if pairs { 2 } else { 1 }] {
                let aside = side.out(run);
                let off = leads.width * 0.5 + 1.0;
                let at = [at[0] + aside[0] * off, at[1] + aside[1] * off];
                // Nor in the midst of a broad street that crosses or joins.
                let on_a_street = self.streets.iter().any(|street| {
                    let mut runs = street.line.windows(2);
                    runs.any(|run| off_segment(at, run[0], run[1]) < street.width * 0.5 + 0.6)
                });
                if clear(at, 0.9) && !on_a_street && left > 0 {
                    self.thing_at(Frame::new(at, [-aside[0], -aside[1]]), 0.9, Use::Light);
                    left -= 1;
                }
            }
            side = side.other();
            out += stride;
        }
    }

    /// Whether the place has more meadow than street.
    fn in_the_country(&self) -> bool {
        matches!(
            self.place,
            PlaceKind::Camp | PlaceKind::Farm | PlaceKind::Ruins | PlaceKind::Village
        )
    }

    /// Raises `brow` under a visitor: what would stand on its sides goes,
    /// for nobody laid that out for a slope.
    fn raise(&mut self, brow: Brow) {
        let [a, b] = Brow::line(brow.at, brow.way, brow.fore);
        let reach = Brow::TOP + Brow::sides(brow.up) * 0.8;
        self.things
            .retain(|thing| off_segment(thing.stand.frame.at, a, b) > reach);
        self.trees
            .retain(|&(tree, _)| off_segment(tree, a, b) > Brow::TOP + 6.0);
        self.brow = Some(brow);
    }

    /// Whether one walks up `brow` by its own way, and on every street over
    /// its foot.
    fn gentle(&self, brow: &Brow, way_in: &[[f32; 2]]) -> bool {
        let streets = self.streets.iter().map(|street| &street.line[..]);
        streets
            .chain([way_in])
            .filter(|line| line.len() > 1)
            .all(|line| {
                let height = |k: usize| {
                    let p = along(line, k as f32 * 6.0).0;
                    self.probe.height_between(p) + brow.height(p)
                };
                let reach = Brow::TOP + Brow::sides(brow.up);
                (1..=(length(line) / 6.0) as usize).all(|k| {
                    apart(along(line, k as f32 * 6.0).0, brow.at) > reach + 9.0
                        || (height(k) - height(k - 1)).abs() < STEEPEST * 6.0
                })
            })
    }

    /// Whether a brow `up` metres high has room at `at`, the nearest house
    /// `near` metres off: its sides on dry ground, clear of all that is built
    /// or tilled.
    fn room_for_a_brow(&self, at: [f32; 2], near: f32, up: f32) -> bool {
        let clear = Brow::clear(up);
        if near < clear {
            return false;
        }
        let dry = self.probe.water_y() + 0.5;
        let foot = Brow::TOP + Brow::sides(up) * 0.7;
        let round = (0..12).all(|k| {
            let turn = k as f32 / 12.0 * std::f32::consts::TAU;
            let p = [
                at[0] + libm::sinf(turn) * foot,
                at[1] + libm::cosf(turn) * foot,
            ];
            self.probe.height_between(p) > dry
        });
        round
            && self.streets.iter().all(|street| {
                let mut runs = street.line.windows(2);
                runs.all(|run| off_segment(at, run[0], run[1]) > clear * 0.8)
            })
            && self.squares.iter().all(|square| square.off(at) > clear)
            && self.fields.iter().all(|field| field.off(at) > clear * 0.6)
            && self
                .land
                .perches
                .iter()
                .all(|perch| apart(perch.frame.at, at) > clear + perch.room)
            && self
                .land
                .hamlets
                .iter()
                .all(|hamlet| apart(hamlet.frame.at, at) > clear + hamlet.room)
            && !self.works_near(at, clear)
    }

    /// The plan's own `arrival`, now and then with the gate behind it: the
    /// street lies open before the visitor then. In the country it may be
    /// under trees.
    pub(super) fn opened(&mut self, arrival: Arrival) -> Arrival {
        let (says, kind) = (self.roll.unit(), self.roll.unit());
        let way = arrival.way();
        let layout = match kind {
            k if k < 0.45 && self.in_the_country() => Layout::Grove,
            k if k < 0.7 => Layout::Foot,
            _ => Layout::Rise,
        };
        let right = arrival.gate_right;
        if arrival.layout != Layout::Forecourt
            || says > 0.6
            || !self.has_room(arrival.at, way, layout, right)
            || (layout == Layout::Grove && !self.has_shade(arrival.at, way, right))
        {
            return arrival;
        }
        Arrival { layout, ..arrival }
    }

    /// Everything that stands and has a roof, world XZ, and the ground it
    /// takes (m).
    fn built(&self) -> Vec<([f32; 2], f32)> {
        let houses = self.plots.iter().chain(&self.broken);
        let huts = self.things.iter().filter(|thing| thing.used == Use::Hut);
        houses
            .map(|plot| (plot.lot.frame.at, plot.lot.half[0].max(plot.lot.half[1])))
            .chain(huts.map(|thing| (thing.stand.frame.at, thing.stand.room)))
            .chain(self.stands.iter().map(|stand| (stand.frame.at, stand.room)))
            .chain(
                self.landmark
                    .iter()
                    .map(|stand| (stand.frame.at, stand.room)),
            )
            .collect()
    }

    /// The spots round the place one could stand at, judged by where they
    /// lie: every second cell of the probe, and the land's own roads.
    fn spots(&self, built: &[([f32; 2], f32)], middle: [f32; 2], side: [f32; 2]) -> Vec<Spot> {
        let step = self.probe.cell_size() * 2.0;
        let edge = self.probe.half_extent() - 60.0;
        let reach = built
            .iter()
            .map(|(at, _)| apart(*at, middle))
            .fold(0.0, f32::max)
            + OFF[1];
        let cells = (reach / step).ceil() as i32;
        let grid = (-cells..=cells).flat_map(|i| {
            (-cells..=cells).map(move |j| {
                (
                    [middle[0] + i as f32 * step, middle[1] + j as f32 * step],
                    0.0,
                )
            })
        });
        // On a road there is a way in already, and it shows where one goes.
        let land = self.land;
        let roads = land
            .ways
            .iter()
            .filter(|way| way.len() > 1)
            .flat_map(|way| {
                let steps = (length(way) / 9.0) as usize;
                (2..=steps).map(move |k| (along(way, k as f32 * 9.0).0, 0.35))
            });
        grid.chain(roads)
            .filter(|(at, _)| at[0].abs() < edge && at[1].abs() < edge)
            .flat_map(|(at, more)| {
                self.pictures(at, more, built, middle, side)
                    .into_iter()
                    .flatten()
            })
            .collect()
    }

    /// What one sees from `at` as it is, and from a brow raised there where
    /// it lies low: judged by how one looks down on the place, and how far
    /// off it is.
    fn pictures(
        &self,
        at: [f32; 2],
        more: f32,
        built: &[([f32; 2], f32)],
        middle: [f32; 2],
        side: [f32; 2],
    ) -> [Option<Spot>; 4] {
        let near = built
            .iter()
            .map(|&(house, room)| apart(at, house) - room)
            .fold(f32::MAX, f32::min);
        let here = self.probe.height_between(at);
        let ground = self.probe.footprint(at, 5.0);
        if !(OFF[0]..OFF[1]).contains(&near)
            || here < self.probe.water_y() + 1.2
            || ground.steepest > 0.17
            || ground.relief > 1.6
        {
            return [None; 4];
        }
        // Between the place and its landmark, where they lie apart.
        let landmark = self.shown_landmark();
        let to = unit([middle[0] - at[0], middle[1] - at[1]]);
        let high = unit([landmark[0] - at[0], landmark[1] - at[1]]);
        let together = to[0] * high[0] + to[1] * high[1];
        if together < 0.6 {
            return [None; 4];
        }
        let way = unit([to[0] + high[0] * 0.8, to[1] + high[1] * 0.8]);
        let far = apart(at, middle);
        let hazy = ((apart(at, landmark) - self.sight) / (self.sight * 0.55)).max(0.0);
        let off = (near - OFF[2]).max(0.0) / (self.sight * 0.33);
        let from = -(to[0] * side[0] + to[1] * side[1]) * 0.45;
        let natural = here - self.probe.height_between(middle);
        let spot = |brow: f32| {
            let over = natural + brow;
            // How steeply one looks down over the first roofs.
            let down = (over + EYE - ROOF * 0.8) / (near + 25.0);
            let height = (down * 3.4).clamp(-0.5, 1.0) - ((over - 45.0) / 60.0).max(0.0);
            Spot {
                at,
                toward: [at[0] + way[0] * far, at[1] + way[1] * far],
                over,
                brow,
                score: together * 0.6 + height - off - hazy + from + more,
            }
        };
        let [low, middling, high] = Brow::HEIGHTS.map(|up| {
            let wanted = natural < 6.0 && natural + up > 5.0;
            (wanted && self.room_for_a_brow(at, near, up)).then(|| spot(up))
        });
        [Some(spot(0.0)), low, middling, high]
    }

    /// The landmark, wherever it stands.
    fn shown_landmark(&self) -> [f32; 2] {
        if self.perched() {
            return self.land.perches[0].frame.at;
        }
        self.landmark
            .map_or(self.seat.frame.at, |stand| stand.frame.at)
    }

    /// What is seen from `spot`: how many of the roofs and the landmark, how
    /// high the ground stands behind them, and water.
    fn shown(&self, spot: &Spot, built: &[([f32; 2], f32)]) -> f32 {
        let here = self.probe.height_between(spot.at) + spot.brow;
        let eye = here + EYE;
        let way = unit([spot.toward[0] - spot.at[0], spot.toward[1] - spot.at[1]]);
        // Nothing rises right before them.
        let walled = (1..=10).any(|k| {
            let out = k as f32 * 4.0;
            let ahead = [spot.at[0] + way[0] * out, spot.at[1] + way[1] * out];
            self.probe.height_between(ahead) > here + 2.0
        });
        if walled {
            return -9.0;
        }
        let step = built.len().div_ceil(16).max(1);
        let roofs: Vec<_> = built.iter().step_by(step).collect();
        let seen = roofs
            .iter()
            .filter(|(at, room)| self.sees(spot.at, eye, *at, ROOF, *room))
            .count();
        let share = seen as f32 / roofs.len() as f32;
        if share < 0.4 {
            return -9.0;
        }
        let landmark = self.shown_landmark();
        let top = self.style.landmark.top * 0.7;
        let great = self.sees(spot.at, eye, landmark, top, self.style.landmark.radius);
        let (mut skyline, mut wet, mut looked) = (0.0f32, 0, 0);
        for k in -3..=3 {
            // Seven looks across the frame, as slopes of the view.
            let aside = k as f32 * 0.2;
            let run = unit([way[0] - way[1] * aside, way[1] + way[0] * aside]);
            let mut highest = 0.0f32;
            let mut out = 60.0;
            while out < FAR {
                let at = [spot.at[0] + run[0] * out, spot.at[1] + run[1] * out];
                let height = self.probe.height_between(at);
                let up = (height - eye) / out;
                highest = highest.max(up);
                looked += 1;
                wet += usize::from(height < self.probe.water_y() && up >= highest - 0.03);
                out += 20.0;
            }
            skyline += highest.min(0.32);
        }
        let (skyline, water) = (skyline / 7.0, wet as f32 / looked as f32);
        // A row of roofs before an empty sky is no country.
        if !great && skyline < 0.06 && water < 0.06 {
            return -9.0;
        }
        share * 0.9 + f32::from(u8::from(great)) * 0.7 + skyline * 5.0 + (water * 2.5).min(0.6)
    }

    /// Whether the ground leaves the point `up` metres over `to` in sight of
    /// `eye` over `from`, short of `room` round it.
    fn sees(&self, from: [f32; 2], eye: f32, to: [f32; 2], up: f32, room: f32) -> bool {
        let long = apart(from, to);
        let top = self.probe.height_between(to) + up;
        let steps = (long / 9.0) as usize;
        (1..steps).all(|k| {
            let out = k as f32 * 9.0;
            if out > long - room {
                return true;
            }
            let share = out / long;
            let at = [0, 1].map(|i| from[i] + (to[i] - from[i]) * share);
            self.probe.height_between(at) < eye + (top - eye) * share
        })
    }

    /// Whether water lies within a stone's throw beside the way of a visitor.
    fn water_beside(&self, at: [f32; 2], way: [f32; 2]) -> bool {
        let sea = self.probe.water_y();
        [-1.0, 1.0].into_iter().any(|side| {
            [18.0, 28.0].into_iter().any(|out| {
                let ahead = [at[0] + way[0] * 14.0, at[1] + way[1] * 14.0];
                let p = [
                    ahead[0] - way[1] * side * out,
                    ahead[1] + way[0] * side * out,
                ];
                self.probe.height_between(p) < sea
            })
        })
    }

    /// Whether most of the trees a visitor would stand under have ground:
    /// under the line trees grow to, off all that is built and out of the way
    /// to the landmark, which is kept open.
    fn has_shade(&self, at: [f32; 2], way: [f32; 2], right: bool) -> bool {
        let line = crate::room::woods::treeline(self.land.relief, self.probe.water_y());
        let landmark = self.shown_landmark();
        let stands = Layout::Grove.stands(at, way, right, &self.style.court);
        let all = Layout::Grove.trees(at, way, &stands);
        let free = |tree: &&[f32; 2]| {
            let height = self.probe.height_between(**tree);
            height < line - 1.0
                && off_segment(**tree, at, landmark) > CORRIDOR_HALF + 1.8
                && height > self.probe.water_y() + 1.5
                && self.probe.slope_at(**tree) < 0.35
                && self
                    .plots
                    .iter()
                    .chain(&self.broken)
                    .all(|plot| plot.lot.off(**tree) > 2.5)
                && self
                    .fields
                    .iter()
                    .chain(&self.squares)
                    .all(|lot| lot.off(**tree) > 5.0)
                && self
                    .stands
                    .iter()
                    .chain(&self.landmark)
                    .all(|stand| apart(stand.frame.at, **tree) > stand.room + 2.0)
                && self.streets.iter().all(|street| {
                    let mut runs = street.line.windows(2);
                    runs.all(|run| off_segment(**tree, run[0], run[1]) > street.width * 0.5 + 2.0)
                })
        };
        all.iter().filter(free).count() >= 7
    }

    /// Whether the gate, the monument and the banner of `layout` have ground
    /// of the visitor's own level round `at`, and the steps ahead are free.
    fn has_room(&self, at: [f32; 2], way: [f32; 2], layout: Layout, right: bool) -> bool {
        let level = self.probe.height_between(at);
        let dry = self.probe.water_y() + 0.8;
        let stands = layout.stands(at, way, right, &self.style.court);
        let ahead = [6.0, 12.0].map(|out| ([at[0] + way[0] * out, at[1] + way[1] * out], 2.5));
        let all = stands.all();
        let on_a_street = all.iter().any(|&(spot, clear)| {
            self.streets.iter().any(|street| {
                street
                    .line
                    .windows(2)
                    .any(|run| off_segment(spot, run[0], run[1]) < clear + street.width * 0.5 + 0.3)
            })
        });
        let landmark = (self.shown_landmark(), self.style.landmark.radius);
        !on_a_street
            && all.iter().chain(&ahead).all(|&(spot, clear)| {
                let ground = self.probe.footprint(spot, clear.max(3.0));
                let height = self.probe.height_between(spot);
                height > dry
                    && (height - level).abs() < 3.0
                    && ground.steepest < 0.42
                    && self
                        .plots
                        .iter()
                        .chain(&self.broken)
                        .all(|plot| plot.lot.off(spot) > clear + 1.5)
                    && self
                        .stands
                        .iter()
                        .chain(&self.landmark)
                        .all(|stand| apart(stand.frame.at, spot) > stand.room + clear + 1.0)
                    && apart(landmark.0, spot) > landmark.1 + clear + 2.0
                    && self.fields.iter().all(|field| field.off(spot) > clear)
            })
    }

    /// The streets one gets about the place on: its own, and the land's where
    /// they touch these.
    fn joined(&self) -> Vec<&Street> {
        let own = self.land.all_ways().filter(|way| way.len() > 1).count();
        let (land, place) = self.streets.split_at(own.min(self.streets.len()));
        let touches = |way: &Street| {
            let ends = [way.line[0], way.line[way.line.len() - 1]];
            place.iter().any(|street| {
                ends.iter().any(|&end| {
                    let mut runs = street.line.windows(2);
                    runs.any(|run| off_segment(end, run[0], run[1]) < 5.0)
                })
            })
        };
        let mut joined: Vec<&Street> = place.iter().collect();
        joined.extend(land.iter().filter(|way| touches(way)));
        joined
    }

    /// A way from the visitor into the place that can be walked: none is
    /// needed on a road, and a spot without one is no arrival.
    fn way_in(
        &self,
        at: [f32; 2],
        way: [f32; 2],
        layout: Layout,
        right: bool,
    ) -> Option<Vec<[f32; 2]>> {
        let stands = layout.stands(at, way, right, &self.style.court).all();
        let mut spots: Vec<[f32; 2]> = self
            .joined()
            .into_iter()
            .flat_map(|street| {
                let steps = (length(&street.line) / 6.0) as usize + 1;
                (0..=steps).map(|k| along(&street.line, k as f32 * 6.0).0)
            })
            .collect();
        spots.extend(self.squares.iter().map(|square| square.frame.at));
        spots.sort_by(|a, b| apart(*a, at).total_cmp(&apart(*b, at)));
        if spots.first().is_some_and(|spot| apart(*spot, at) < 3.0) {
            return Some(Vec::new());
        }
        // It sets out the way the visitor looks.
        let first = [at[0] + way[0] * 7.0, at[1] + way[1] * 7.0];
        spots.iter().take(80).find_map(|&spot| {
            if apart(spot, first) > OFF[1] + 30.0 {
                return None;
            }
            let line = vec![at, first, spot];
            let open = self.walked(&line)
                && (0..=(length(&line) / 3.0) as usize).all(|k| {
                    let p = along(&line, k as f32 * 3.0).0;
                    self.plots
                        .iter()
                        .chain(&self.broken)
                        .all(|plot| plot.lot.off(p) > 2.0)
                        && self
                            .stands
                            .iter()
                            .chain(&self.landmark)
                            .all(|stand| apart(stand.frame.at, p) > stand.room)
                        && stands
                            .iter()
                            .all(|&(stand, clear)| apart(stand, p) > clear + 1.8)
                        && self.fields.iter().all(|field| field.off(p) > 1.0)
                });
            open.then_some(line)
        })
    }
}

/// The middle of what is built, the outliers of a hamlet across the water
/// left out.
fn middle(built: &[([f32; 2], f32)]) -> Option<[f32; 2]> {
    if built.is_empty() {
        return None;
    }
    let mut xs: Vec<f32> = built.iter().map(|(at, _)| at[0]).collect();
    let mut zs: Vec<f32> = built.iter().map(|(at, _)| at[1]).collect();
    xs.sort_by(f32::total_cmp);
    zs.sort_by(f32::total_cmp);
    Some([xs[xs.len() / 2], zs[zs.len() / 2]])
}
