//! Ways into and through the hills of a seeded world (#2120).
//!
//! A tunnel begins at a *foot*: level ground one gets to, with a steep rise
//! right behind it. From one foot to another across high ground runs a way
//! through, where the way round is much longer; and into the rise behind a
//! foot goes a cave.
//!
//! Its floor has to be known to the centimetre, for what stands on it is put
//! there by its height: so the ground before a mouth is made level at a
//! height that is told, whatever it was ([`Mouth::shapes`]).

use super::{Asked, OFF_TOWN};
use crate::pds::{Fp, LandShapeKind, ShapedPiece, TunnelEnd, TunnelMade};
use crate::room::afoot::{Afoot, Door, Reached, Under};
use crate::room::land::{Roll, apart, unit};
use crate::room::siting::{RIM, TerrainProbe};
use crate::seeded::ThemeArchetype;

/// Half the width of a tunnel, and its headroom (m).
const HALF: f32 = 2.5;
const HEADROOM: f32 = 4.2;

/// How far into the hill from the middle of its foot a tunnel's floor begins
/// (m): on the level ground, by its edge.
const BEGINS: f32 = 2.0;

/// How much ground lies over a tunnel's crown at the least as the probe reads
/// it, which misses a dip of a metre or two (m).
const OVER: f32 = 4.0;

/// How high the floor lies over the level ground before it (m): the dig's own.
const SILL: f32 = 0.02;

/// What a theme's people line their tunnels with.
pub fn made(theme: ThemeArchetype, roll: &mut Roll) -> TunnelMade {
    use ThemeArchetype::*;
    let own = match theme {
        AncientClassical | Mesoamerican | GothicHorror | Fantasy => TunnelMade::Stone,
        Medieval | Nordic | FeudalJapan | RuralFarmland | WildWest | PostApoc => TunnelMade::Timber,
        ModernCity | Suburban | CivicCampus | SportsRec | Roadside | CoastalResort => {
            TunnelMade::Concrete
        }
        IndustrialPark | Cyberpunk | Steampunk | SpaceOutpost | AlienMonolithic => {
            TunnelMade::Metal
        }
        Solarpunk | AlienOrganic | Pirate => TunnelMade::Rock,
    };
    if roll.chance(0.25) {
        TunnelMade::Rock
    } else {
        own
    }
}

/// Level ground with a rise behind it.
#[derive(Clone, Copy, Debug)]
pub struct Foot {
    pub at: [f32; 2],
    /// Into the hill, a unit vector.
    pub into: [f32; 2],
    /// How far it lies from the town (m).
    pub far: f32,
}

/// Where a tunnel comes out.
#[derive(Clone, Copy, Debug)]
pub struct Mouth {
    /// The middle of the level ground before it, world XZ.
    pub at: [f32; 2],
    /// How high that lies.
    pub floor: f32,
}

impl Mouth {
    /// The level ground: all of it sunk to the sea, and raised from there.
    fn shapes(&self, probe: &TerrainProbe) -> [ShapedPiece; 2] {
        const WIDE: f32 = 11.0;
        let shape = |kind, width: f32, sides: f32, height: f32| {
            let mut piece = ShapedPiece::new(kind, [self.at]);
            piece.width = Fp(width);
            piece.sides = Fp(sides);
            piece.height = Fp(height);
            piece.weathered = Fp(0.0);
            piece.seeded = true;
            piece
        };
        [
            shape(LandShapeKind::Bay, WIDE * 0.9, WIDE * 0.05, 1.0),
            shape(
                LandShapeKind::Level,
                WIDE,
                6.0,
                self.floor - probe.water_y() + 0.25,
            ),
        ]
    }
}

fn dug(line: [[f32; 2]; 2], made: TunnelMade, end: TunnelEnd, chamber: f32) -> ShapedPiece {
    let mut piece = ShapedPiece::new(LandShapeKind::Tunnel, line);
    piece.width = Fp(HALF * 2.0);
    piece.height = Fp(HEADROOM);
    piece.sides = Fp(chamber);
    piece.made = made;
    piece.end = end;
    piece.seed = (line[0][0].abs() * 8.0) as u32;
    piece.seeded = true;
    piece
}

/// A way through a hill.
#[derive(Clone, Debug)]
pub struct Through {
    /// The end nearer the town first.
    pub ends: [Mouth; 2],
    pub made: TunnelMade,
}

impl Through {
    /// How long it is (m).
    pub fn long(&self) -> f32 {
        apart(self.ends[0].at, self.ends[1].at)
    }

    /// How far `p` lies off it (m).
    pub fn off(&self, p: [f32; 2]) -> f32 {
        crate::room::paths::off_segment(p, self.ends[0].at, self.ends[1].at)
    }

    /// The way from the first end to the second, a unit vector.
    pub fn run(&self) -> [f32; 2] {
        let [a, b] = self.ends.map(|end| end.at);
        unit([b[0] - a[0], b[1] - a[1]])
    }

    /// Where its floor begins and ends.
    fn line(&self) -> [[f32; 2]; 2] {
        let run = self.run();
        let [a, b] = self.ends.map(|end| end.at);
        [
            [a[0] + run[0] * BEGINS, a[1] + run[1] * BEGINS],
            [b[0] - run[0] * BEGINS, b[1] - run[1] * BEGINS],
        ]
    }

    /// The point `along` of its floor, `across` metres right of its middle.
    pub fn point(&self, along: f32, across: f32) -> [f32; 3] {
        let [a, b] = self.line();
        let run = self.run();
        let t = (along / apart(a, b)).clamp(0.0, 1.0);
        let floor = self.ends[0].floor + (self.ends[1].floor - self.ends[0].floor) * t;
        [
            a[0] + run[0] * along - run[1] * across,
            floor + SILL,
            a[1] + run[1] * along + run[0] * across,
        ]
    }

    pub fn shapes(&self, probe: &TerrainProbe) -> Vec<ShapedPiece> {
        let ends = self.ends.iter().flat_map(|end| end.shapes(probe));
        ends.chain([dug(self.line(), self.made, TunnelEnd::Through, 0.0)])
            .collect()
    }
}

/// A cave with a hall at its end.
#[derive(Clone, Debug)]
pub struct Cave {
    /// The level ground before it, world XZ.
    pub mouth: [f32; 2],
    /// The middle of its hall.
    pub middle: [f32; 2],
    /// The radius of the hall (m).
    pub hall: f32,
    /// How high its floor lies.
    pub floor: f32,
    pub made: TunnelMade,
}

impl Cave {
    pub fn shapes(&self, probe: &TerrainProbe) -> Vec<ShapedPiece> {
        let into = unit([
            self.middle[0] - self.mouth[0],
            self.middle[1] - self.mouth[1],
        ]);
        let begins = [
            self.mouth[0] + into[0] * BEGINS,
            self.mouth[1] + into[1] * BEGINS,
        ];
        let mouth = Mouth {
            at: self.mouth,
            floor: self.floor - SILL,
        };
        let mut shapes = mouth.shapes(probe).to_vec();
        shapes.push(dug(
            [begins, self.middle],
            self.made,
            TunnelEnd::Cave,
            self.hall - HALF,
        ));
        shapes
    }
}

/// Where the hills of a world can be gone into.
pub(super) fn feet(
    asked: &Asked,
    ways: &[[f32; 2]],
    walked: &Afoot,
    on_foot: &Reached,
) -> Vec<Foot> {
    let probe = asked.probe;
    let mut feet = Vec::new();
    let half = probe.half_extent() - 45.0;
    let steps = (2.0 * half / 8.0) as usize;
    for c in 0..steps * steps {
        let at = [
            (c % steps) as f32 * 8.0 - half,
            (c / steps) as f32 * 8.0 - half,
        ];
        if walked.under(at) != Under::Land {
            continue;
        }
        // Where one gets to by the tunnel alone, it lies past everything.
        let far = walked.far(on_foot, at).unwrap_or(f32::INFINITY);
        if far.is_finite() && far > super::FARTHEST {
            continue;
        }
        let here = probe.height_between(at);
        let rise = |r: f32, [dx, dz]: [f32; 2]| {
            probe.height_between([at[0] + dx * r, at[1] + dz * r]) - here
        };
        let up = RIM.iter().any(|&way| rise(18.0, way) >= HEADROOM + 2.0);
        if !up {
            continue;
        }
        let ground = probe.footprint(at, 6.0);
        if ground.above_water < 1.2 || ground.relief > 5.0 {
            continue;
        }
        if asked.off_town(at) < OFF_TOWN * 0.6 || asked.off_ways(ways, at) < 14.0 {
            continue;
        }
        for &into in &RIM {
            // Level where one stands, and before one's back, and no bank at
            // the edge of what is made level there.
            let open =
                rise(-8.0, into).abs() < 2.6 && rise(-14.0, into) < 4.0 && rise(-17.0, into) > -4.0;
            if open && rise(12.0, into) > 2.5 && rise(18.0, into) >= HEADROOM + 2.0 {
                feet.push(Foot { at, into, far });
            }
        }
    }
    feet
}

/// The caves that can be dug from `feet`, and what speaks for each.
pub(super) fn caves(
    probe: &TerrainProbe,
    feet: &[Foot],
    made: TunnelMade,
    dramatic: f32,
) -> Vec<(Cave, f32)> {
    let mut caves: Vec<(Cave, f32)> = Vec::new();
    for foot in feet
        .iter()
        .filter(|foot| foot.far >= super::NEAREST && foot.far.is_finite())
    {
        let floor = probe.height_between(foot.at);
        let point = |along: f32, across: f32| {
            [
                foot.at[0] + foot.into[0] * along - foot.into[1] * across,
                foot.at[1] + foot.into[1] * along + foot.into[0] * across,
            ]
        };
        for (deep, hall) in [(38.0, 8.0), (31.0, 7.0), (26.0, 6.0)] {
            // As high as its hall is wide, about ([`crate::terrain`] on the
            // app's side raises it by 0.45 of what it is wider).
            let crown = HEADROOM + (hall - HALF) * 0.45;
            let middle = BEGINS + deep;
            let over = |along: f32, across: f32| probe.height_between(point(along, across)) - floor;
            let covered = [-1.0, -0.5, 0.0, 0.5, 1.0].iter().all(|&u| {
                [-1.0, 0.0, 1.0].iter().all(|&v: &f32| {
                    over(middle + v * (hall + 1.0), u * (hall + 1.0)) >= crown + OVER
                })
            });
            let led = [18.0, 24.0]
                .iter()
                .filter(|&&along| along < middle - hall)
                .all(|&along| over(along, 0.0) >= HEADROOM + 2.0);
            if covered && led {
                let far = (foot.far - super::BEST).abs() / 420.0;
                let score = 0.6 + hall * 0.06 + dramatic * 0.2 - far;
                caves.push((
                    Cave {
                        mouth: foot.at,
                        middle: point(middle, 0.0),
                        hall,
                        floor: floor + SILL,
                        made,
                    },
                    score,
                ));
                break;
            }
        }
    }
    caves
}

/// The way through a hill that saves the longest way round, where one saves
/// enough of it; it is a [`Door`] in `walked` from then on.
pub(super) fn through(
    probe: &TerrainProbe,
    walked: &mut Afoot,
    on_foot: &Reached,
    feet: &[Foot],
    made: TunnelMade,
) -> Option<Through> {
    /// The shortest and the longest worth a walk in the dark (m).
    const LONG: (f32, f32) = (36.0, 130.0);
    /// How far to one side of the straight way a foot may look, as the cosine.
    const FACING: f32 = 0.9;
    /// How many are looked at closely.
    const CLOSELY: usize = 10;

    let mut spans: Vec<(f32, Foot, Foot)> = Vec::new();
    for a in feet.iter().filter(|a| a.far.is_finite() && a.far <= 420.0) {
        for b in feet {
            let long = apart(a.at, b.at);
            if !(LONG.0..=LONG.1).contains(&long) || b.far < a.far {
                continue;
            }
            let run = unit([b.at[0] - a.at[0], b.at[1] - a.at[1]]);
            let faces = |foot: &Foot, way: f32| {
                (foot.into[0] * run[0] + foot.into[1] * run[1]) * way >= FACING
            };
            if !faces(a, 1.0) || !faces(b, -1.0) {
                continue;
            }
            let (from, to) = (probe.height_between(a.at), probe.height_between(b.at));
            if (to - from).abs() > long * 0.2 {
                continue;
            }
            // Under the hill all the way but at its ends.
            let steps = (long / 6.0) as usize;
            let covered = (0..=steps).all(|k| {
                let along = long * k as f32 / steps as f32;
                if along < 17.0 || along > long - 17.0 {
                    return true;
                }
                let floor = from + (to - from) * along / long;
                [-HALF, 0.0, HALF].iter().all(|&across| {
                    let at = [
                        a.at[0] + run[0] * along - run[1] * across,
                        a.at[1] + run[1] * along + run[0] * across,
                    ];
                    probe.height_between(at) >= floor + HEADROOM + OVER * 0.7
                })
            });
            if covered {
                // What it saves at the least, and how near the town it begins.
                let saved = (b.far - a.far).min(500.0) - long;
                spans.push((saved - a.far * 0.3 - long * 0.4, *a, *b));
            }
        }
    }
    spans.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut looked: Vec<[f32; 2]> = Vec::new();
    let mut best: Option<(f32, Foot, Foot)> = None;
    for (_, a, b) in spans {
        if looked.iter().any(|&at| apart(at, b.at) < 30.0) {
            continue;
        }
        if looked.len() >= CLOSELY {
            break;
        }
        looked.push(b.at);
        let long = apart(a.at, b.at);
        let round = walked.reach(&[a.at], false);
        let past = walked.far(&round, b.at);
        let worth = match past {
            Some(way) if way >= long * 2.4 => way.min(600.0) - long,
            Some(_) => continue,
            // Land nobody got to before: as much of it as there is.
            None => {
                let beyond = walked.reach(&[b.at], false);
                let wide = walked
                    .points()
                    .filter(|&p| walked.far(&beyond, p).is_some_and(|far| far < 300.0))
                    .count();
                if wide < 160 {
                    continue;
                }
                400.0
            }
        } - walked.far(on_foot, a.at).unwrap_or(0.0) * 0.3;
        if best.as_ref().is_none_or(|(kept, ..)| worth > *kept) {
            best = Some((worth, a, b));
        }
    }
    let (_, a, b) = best?;
    let mouth = |foot: &Foot| Mouth {
        at: foot.at,
        floor: probe.height_between(foot.at),
    };
    let through = Through {
        ends: [mouth(&a), mouth(&b)],
        made,
    };
    walked.open(Door {
        ends: through.ends.map(|end| end.at),
        long: through.long(),
    });
    Some(through)
}
