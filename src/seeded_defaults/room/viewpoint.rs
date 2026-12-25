//! Arrival at a viewpoint (#1777) - where a seeded world's visitor lands:
//! out at its settlement's edge, on level ground, looking at its landmark
//! across a clear view.
//!
//! The landing used to stand in the landmark's lap - a median 22 m from it,
//! the gate 4.5 m ahead on the sightline - so the first frame held the gate
//! and the landmark's foot. Now the settlement plan picks a viewpoint as
//! soon as its primary landmark stands, before anything else is sited, so
//! the secondaries and props keep off the forecourt and off the view
//! ([`Viewpoint::keep_outs`]):
//!
//! - **At a distance scaled to the landmark** - far enough that it fills
//!   about a third of the frame's height and half its width - asked for
//!   within [`MIN_VIEW`] to [`MAX_VIEW`] of its middle, and tried at 0.7 to
//!   1.4 of that where the ground asks ([`DISTANCE_STEPS`]).
//! - **On gentle, dry ground**: the visitor's spot level, the forecourt
//!   round it - the gate and the monument on their plinths - no cliff,
//!   read on the probe as a member's ground is; a gentler tier of the two
//!   ([`TIERS`]) only where no site is level enough.
//! - **In sight of it**: the probe's ground stays [`SIGHT_MARGIN`] under the
//!   line from the arrival camera to the landmark's middle - the full map's
//!   ground wanders between the probe's samples - and the way there crosses
//!   no water.
//! - **Scored** on that distance, on standing above the landmark rather than
//!   under it, on level ground, on seeing its top as well as its middle, and
//!   on water off the axis of the view, a second thing to look at.
//!
//! **Which way they arrive** (#2092): the above is a forecourt, one of the
//! five [`Layout`]s a world can open with. Each has distances, ground and a
//! score of its own ([`Viewpoint::choose`]), the seed's [`Taste`] raises
//! each, and the best of all is the world's.
//!
//! A world's candidate settlements are compared by their viewpoints
//! ([`Viewpoint::score`]) and by what their first frames show
//! ([`Viewpoint::frames`], #1778).
//!
//! It also sets the arrival camera's pitch ([`arrival_pitch`]): the orbit
//! camera's rest pitch frames nothing above its own eye, so a landmark more
//! than about six metres tall was cut off at any distance. The landing
//! carries the pitch that shows the landmark's top under the frame's edge.
//!
//! The probe cannot see everything the compile does: a landmark or a
//! landing can stand where the full map has water, or a steep spot the
//! probe smooths away, and the compile walks it off. So the primary landmark
//! keeps a freeboard over the water (`settlement::LANDMARK_FREEBOARD`: over
//! seeds 0-299 the compile walked 6 landmarks in 211, against 17 without
//! it), the landing walks off water and steep ground as the landmark does,
//! and where the compile walks either it turns the landing to face the
//! landmark where it stands (`world_builder::compile::landing_on`).
//!
//! Every decision here reads the probe with plain arithmetic and libm's
//! trigonometry (#1132), and the landmark's height comes in rounded to the
//! decimetre (`settlement::landmark_top`), so every peer picks the same
//! viewpoint - but for a landmark whose measured height falls within a hair
//! of a rounding step.

use super::layout::{Court, Layout, Stands, Taste};
use super::siting::{RIM, TerrainProbe};

/// The nearest distance from its landmark's middle a viewpoint asks for
/// (m), which it stands at 0.7 of where the ground asks ([`DISTANCE_STEPS`]):
/// a poor world's landmark - a hovel, a lean-to, a crash shelter - stands 2
/// to 4 m tall and read as a speck from 60.
pub const MIN_VIEW: f32 = 30.0;

/// The farthest it asks for (m), which it stands at 1.4 of at the most.
pub const MAX_VIEW: f32 = 150.0;

/// How far a viewpoint stands per metre of its landmark's height: it shows
/// the landmark about a third of the lens's 45 degrees tall (one over the
/// tangent of 15 degrees).
pub(super) const VIEW_PER_HEIGHT: f32 = 3.7;

/// And per metre of the landmark's ground radius: about half the frame's
/// width.
const VIEW_PER_RADIUS: f32 = 3.1;

/// The distances tried, as shares of the one the landmark asks for, the
/// preferred first.
const DISTANCE_STEPS: [f32; 5] = [1.0, 0.85, 1.2, 0.7, 1.4];

/// The radius of the forecourt's ground (m): the landing, its gate, its
/// monument and its banner ([`super::GatewaySpot::at_viewpoint`],
/// [`super::MonumentSpot::at_viewpoint`],
/// [`super::MonumentSpot::banner_at_viewpoint`]) and the room to stand
/// about them.
pub const FORECOURT: f32 = 14.0;

/// The radius of the spot the visitor is set down on (m).
pub(super) const LANDING_SPOT: f32 = 4.0;

/// How level the ground must be, tier by tier, on the probe. The gentler
/// tier is tried only where nothing passes the level one: a landmark on a
/// crest is ringed by slopes.
const TIERS: [Tier; 2] = [
    Tier {
        landing_relief: 0.8,
        landing_slope: 0.15,
        forecourt_relief: 4.0,
        stand_relief: 1.8,
    },
    Tier {
        landing_relief: 1.5,
        landing_slope: 0.25,
        forecourt_relief: 6.0,
        stand_relief: 2.8,
    },
];

/// One of [`TIERS`].
struct Tier {
    /// The most relief the landing's spot may have (m).
    landing_relief: f32,
    /// The steepest the landing's spot may be at its middle and rim
    /// (rise/run): a body set down on a slope stands tilted with it.
    landing_slope: f32,
    /// The most relief the forecourt's ground may have (m): its gate and
    /// its monument stand on plinths that take up a fall of their own
    /// (#1009).
    forecourt_relief: f32,
    /// The most relief the ground under a gate, a monument or a banner may
    /// have where its own ground is read, and how far over or under the
    /// landing its middle may lie, half as much again (m).
    stand_relief: f32,
}

impl Tier {
    /// The steepest the ground under a gate, a monument or a banner may be
    /// (rise/run): half as steep again as the landing's own. The compile
    /// walks a thing off ground steeper than it stands on, and a gate went
    /// tens of metres from the visitor it was set beside.
    fn stand_slope(&self) -> f32 {
        self.landing_slope * 1.5
    }
}

/// How far the probe's ground stays under a line of sight (m): the full
/// map's ground wanders a metre or two either side of the probe's between
/// its samples, and up to several metres on broken ground.
const SIGHT_MARGIN: f32 = 2.0;

/// How far along a line of sight from either end [`SIGHT_MARGIN`] grows
/// to its whole (m): the line starts at the camera's eye a few metres over
/// the ground and comes down to the landmark's own.
const SIGHT_RAMP: f32 = 15.0;

/// What a site on the gentler of the [`TIERS`] scores under one on the
/// level tier, per tier ([`Viewpoint::score`]).
const TIER_COST: f32 = 1.0;

/// The radius of the ground read round a landing whose gate and monument are
/// read on ground of their own (m): room to stand and turn about in.
const NEAR_GROUND: f32 = 7.0;

/// How far short of the landmark's clearance an arrival at its foot stands
/// (m), the nearest first.
const FOOT_STEPS: [f32; 5] = [10.0, 11.5, 13.0, 15.0, 17.5];

/// The most of the distance its landmark asks for that still counts as its
/// foot: past it the landmark looks as it does from a forecourt.
const FOOT_SHARE: f32 = 0.8;

/// The least a landmark is tall that is looked up at from its foot (m): a
/// hovel or a wreck fills no more of the frame from there than from afar.
const FOOT_TALL: f32 = 6.0;

/// How far over the landmark's ground a height stands at the least, and how
/// far the ground ahead of it falls within [`BROW`] (m).
const RISE_UP: f32 = 8.0;
const RISE_FALL: f32 = 4.0;
const BROW: f32 = 28.0;

/// The nearest a height, a shore and a grove look at a landmark from (m):
/// there is a hillside, a shore or a wood to see on the way.
const OPEN_VIEW: f32 = 45.0;

/// How far from the landmark a shore is looked for, and how near the water
/// its landing stands (m).
const FARTHEST_SHORE: f32 = 170.0;
const NEAR_WATER: f32 = 35.0;

/// The least of the ground in the first frame that is water at a shore.
const WET_SHARE: f32 = 0.06;

/// The fewest trees a grove stands with, and the steepest ground one stands
/// on (rise/run) - what the woods themselves grow on.
const GROVE_LEAST: usize = 7;
const TREE_SLOPE: f32 = 0.4;

/// How far off the view's heading a building may stand and still show in
/// the first frame ([`Viewpoint::frames`], rad): 30 degrees, inside the
/// 16:9 frame's half-width of about 36.
const FRAME_HALF: f32 = std::f32::consts::FRAC_PI_6;

/// How far from the camera a building shows in the first frame for
/// anything ([`Viewpoint::frames`], m).
const FRAME_REACH: f32 = 200.0;

/// How high over its ground a building is looked for in the first frame
/// ([`Viewpoint::frames`], m): its first storey.
const FRAMED_UP: f32 = 3.0;

/// Half the width of the view down to the landmark (m): the gate and the
/// monument stand outside it, and the settlement's buildings keep off it.
pub const CORRIDOR_HALF: f32 = 3.5;

/// How far below level the arrival camera may look at the least (rad): its
/// eye 0.6 m over the body at the orbit's rest radius.
const MIN_PITCH: f32 = 0.05;

/// The steps the arrival pitch is lowered in from the orbit's rest (rad).
const PITCH_STEP: f32 = 0.01;

/// How far under the frame's top edge the landmark's top stays (rad, 2
/// degrees).
const TOP_MARGIN: f32 = 0.035;

/// How high over the ground behind the landing the arrival camera's eye must
/// stand (m): the clearance the orbit camera keeps in play. A lower eye was
/// let through once (#2075), and the camera then slid in along its line to
/// find its metre and ended inside the visitor's own back.
const EYE_CLEARANCE: f32 = crate::config::camera::TERRAIN_CLEARANCE;

/// How much more than [`EYE_CLEARANCE`] the arrival camera is given over the
/// world's own ground ([`pitch_over_ground`], m): a body standing after its
/// fall stands a little lower than it was set down, and its camera with it.
const EYE_SLACK: f32 = 0.3;

/// The steepest an arrival camera is lifted to over rising ground
/// ([`pitch_over_ground`], rad): about 50 degrees, over any slope a landing
/// is left on, and still a look ahead rather than one from straight above.
const MAX_LIFTED_PITCH: f32 = 0.9;

/// How far up from the ground the body the camera looks at stands (m) -
/// the spawn's own set-down ([`crate::config::rover::SPAWN_HEIGHT_OFFSET`]).
const FOCUS_UP: f32 = crate::config::rover::SPAWN_HEIGHT_OFFSET;

/// A seeded world's arrival (#1777).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewpoint {
    /// Where the visitor lands, centred world XZ.
    pub landing: [f32; 2],
    /// The way the landing looks, a unit vector on the ground: at the
    /// landmark, or a little past it (#2092, [`Layout`]).
    pub toward: [f32; 2],
    /// The way to the landmark, a unit vector on the ground.
    pub way: [f32; 2],
    /// The arrival camera's pitch, radians below level ([`arrival_pitch`]).
    pub pitch: f32,
    /// How the site scored against the others round its landmark (see the
    /// module docs), [`TIER_COST`] off for each tier gentler than the level
    /// one: what a settlement's layouts compare their arrivals by (#1778).
    /// The world's taste for its layout is in it (#2092).
    pub score: f32,
    /// Which way it arrives (#2092), and where its gate, its monument and
    /// its banner stand.
    pub layout: Layout,
    pub stands: Stands,
}

/// The landmark a viewpoint is sought for.
#[derive(Clone, Copy, Debug)]
pub struct Subject {
    /// Where it stands, and the radius of its ground.
    pub at: [f32; 2],
    pub radius: f32,
    /// How tall it stands over that ground (m).
    pub top: f32,
    /// How far round it is kept clear (m).
    pub clear: f32,
}

/// What a world wants of its arrival.
#[derive(Clone, Copy, Debug)]
pub struct Wish {
    pub taste: Taste,
    /// What stands there.
    pub court: Court,
    /// The highest ground a tree of the world's grows on (world Y); `None`
    /// for a world without the trees a grove is made of.
    pub trees: Option<f32>,
    /// Which side of the way its gate stands on, where either will do: the
    /// right, seen from the landing, where `true`.
    pub gate_right: bool,
}

/// One site as a layout tries it.
struct Site {
    landing: [f32; 2],
    /// The bearing of [`RIM`] it stands on from the landmark.
    out: usize,
    way: [f32; 2],
    distance: f32,
    /// The distance the layout would have it at.
    want: f32,
}

impl Viewpoint {
    /// The arrival of a world that wants `wish`, over the landmark `subject`:
    /// of the [`Layout`]s its ground bears, the one whose best site scores
    /// most with the world's taste for it - the first of equals, `None`
    /// where none fits (#2092).
    ///
    /// Each layout looks round 24 bearings at five distances (see the module
    /// docs), on the first of the [`TIERS`] any of its sites passes.
    pub fn choose(probe: &TerrainProbe, subject: &Subject, wish: &Wish) -> Option<Self> {
        let mut best: Option<Self> = None;
        for layout in Layout::ALL {
            let Some(taste) = wish.taste.wants(layout) else {
                continue;
            };
            let found = TIERS.iter().enumerate().find_map(|(gentler, tier)| {
                Self::choose_on(probe, subject, wish, layout, tier).map(|found| Self {
                    score: found.score - TIER_COST * gentler as f32 + taste,
                    ..found
                })
            });
            if let Some(found) = found
                && best.is_none_or(|kept| found.score > kept.score)
            {
                best = Some(found);
            }
        }
        best
    }

    /// The best site of `layout` on the ground `tier` allows, the first of
    /// equals, its score without the world's taste.
    fn choose_on(
        probe: &TerrainProbe,
        subject: &Subject,
        wish: &Wish,
        layout: Layout,
        tier: &Tier,
    ) -> Option<Self> {
        if layout == Layout::Grove && wish.trees.is_none() {
            return None;
        }
        if layout == Layout::Foot && subject.top < FOOT_TALL {
            return None;
        }
        let asked = (subject.top * VIEW_PER_HEIGHT)
            .max(subject.radius * VIEW_PER_RADIUS)
            .clamp(MIN_VIEW, MAX_VIEW);
        let (want, distances) = match layout {
            Layout::Forecourt => (asked, DISTANCE_STEPS.map(|share| asked * share)),
            Layout::Foot => (
                subject.clear + FOOT_STEPS[0],
                FOOT_STEPS.map(|short| subject.clear + short),
            ),
            Layout::Rise | Layout::Shore | Layout::Grove => {
                let want = asked.max(OPEN_VIEW);
                (want, DISTANCE_STEPS.map(|share| want * share))
            }
        };
        let least = match layout {
            Layout::Foot => 0.0,
            // Past the last of its trees, or of the row down its side.
            Layout::Shore | Layout::Grove => subject.clear + 2.0 * FORECOURT,
            _ => subject.clear + FORECOURT,
        };
        let most = match layout {
            Layout::Foot => asked * FOOT_SHARE,
            _ => f32::INFINITY,
        };
        let edge = probe.half_extent() - FORECOURT - probe.cell_size();
        if layout == Layout::Shore {
            // By the water rather than round the landmark: few of the
            // bearings meet a bank.
            let mut best: Option<Viewpoint> = None;
            for landing in probe.banks(subject.at, FARTHEST_SHORE, NEAR_WATER) {
                let to = [subject.at[0] - landing[0], subject.at[1] - landing[1]];
                let distance = (to[0] * to[0] + to[1] * to[1]).sqrt();
                if !(least..=FARTHEST_SHORE).contains(&distance)
                    || landing[0].abs() > edge
                    || landing[1].abs() > edge
                {
                    continue;
                }
                let site = Site {
                    landing,
                    out: 0,
                    way: [to[0] / distance, to[1] / distance],
                    distance,
                    want,
                };
                let found = Self::at_site(probe, subject, wish, layout, tier, &site);
                if let Some(found) = found
                    && best.is_none_or(|kept: Viewpoint| found.score > kept.score)
                {
                    best = Some(found);
                }
            }
            return best;
        }
        let mut best: Option<Viewpoint> = None;
        for distance in distances {
            if distance < least || distance > most {
                continue;
            }
            for (k, &out) in RIM.iter().enumerate() {
                let landing = [
                    subject.at[0] + out[0] * distance,
                    subject.at[1] + out[1] * distance,
                ];
                if landing[0].abs() > edge || landing[1].abs() > edge {
                    continue;
                }
                let site = Site {
                    landing,
                    out: k,
                    way: [-out[0], -out[1]],
                    distance,
                    want,
                };
                let found = Self::at_site(probe, subject, wish, layout, tier, &site);
                if let Some(found) = found
                    && best.is_none_or(|kept: Viewpoint| found.score > kept.score)
                {
                    best = Some(found);
                }
            }
        }
        best
    }

    /// `layout` at `site`, where `tier`'s ground bears it: scored, without
    /// the world's taste.
    fn at_site(
        probe: &TerrainProbe,
        subject: &Subject,
        wish: &Wish,
        layout: Layout,
        tier: &Tier,
        site: &Site,
    ) -> Option<Self> {
        let &Site { landing, way, .. } = site;
        let spot = probe.footprint(landing, LANDING_SPOT);
        if spot.relief > tier.landing_relief || spot.steepest > tier.landing_slope || !spot.is_dry()
        {
            return None;
        }
        let base = probe.height_between(subject.at);
        let up = probe.height_between(landing) - base;
        if layout == Layout::Rise {
            let brow = [landing[0] + way[0] * BROW, landing[1] + way[1] * BROW];
            if up < RISE_UP || base + up - probe.height_between(brow) < RISE_FALL {
                return None;
            }
        }
        // A forecourt is read as one piece of ground; the others' things
        // stand further apart, and each is read where it stands.
        let ground = match layout {
            Layout::Forecourt => probe.footprint(landing, FORECOURT),
            _ => probe.footprint(landing, NEAR_GROUND),
        };
        if ground.relief > tier.forecourt_relief || !ground.is_dry() {
            return None;
        }
        if !dry_way(probe, landing, subject.at) {
            return None;
        }
        // On the side the world's own things stand on, else on the other. By
        // the water the side is the land's.
        let mut best: Option<Viewpoint> = None;
        for right in [wish.gate_right, !wish.gate_right] {
            let stands = layout.stands(landing, way, right, &wish.court);
            if !bears(probe, tier, layout, landing, &stands, subject) {
                continue;
            }
            let toward = layout.look(way, right);
            let top_y = base + subject.top;
            let pitch = arrival_pitch(
                probe,
                landing,
                toward,
                subject.at,
                top_y,
                layout.most_pitch(),
            );
            let eye = camera_eye(probe, landing, toward, pitch);
            if probe.height_between([eye[0], eye[2]]) > eye[1] - EYE_CLEARANCE
                || !in_sight(
                    probe,
                    eye,
                    subject.at,
                    base + subject.top * 0.5,
                    subject.radius,
                )
            {
                continue;
            }
            let mut score = -((site.distance - site.want).abs() / site.want) * 2.0;
            score -= ground.relief * 0.25 + spot.relief;
            if in_sight(probe, eye, subject.at, top_y, subject.radius) {
                score += 0.5;
            }
            score += match layout {
                Layout::Forecourt => {
                    let water = water_aside(probe, landing, site.out);
                    up.clamp(-10.0, 15.0) * 0.1 + if water { 1.0 } else { 0.0 }
                }
                Layout::Foot => up.clamp(-10.0, 0.0) * 0.1 + 0.5,
                Layout::Rise => (up * 0.1).min(1.5),
                Layout::Shore => {
                    let share = wet_share(probe, eye, toward);
                    if share < WET_SHARE {
                        continue;
                    }
                    (share * 4.0).min(1.5)
                }
                Layout::Grove => {
                    let trees = layout.trees(landing, way, &stands);
                    let highest = wish.trees.unwrap_or(f32::NEG_INFINITY);
                    let grown = trees
                        .iter()
                        .filter(|at| {
                            probe.footprint(**at, 1.0).is_dry()
                                && probe.slope_at(**at) < TREE_SLOPE
                                && probe.height_between(**at) < highest
                        })
                        .count();
                    if grown < GROVE_LEAST {
                        continue;
                    }
                    up.clamp(-10.0, 5.0) * 0.1 + 0.1 * grown as f32
                }
            };
            if best.is_none_or(|kept| score > kept.score) {
                best = Some(Viewpoint {
                    landing,
                    toward,
                    way,
                    pitch,
                    score,
                    layout,
                    stands,
                });
            }
            if layout != Layout::Shore {
                break;
            }
        }
        best
    }

    /// Where the trees stand that this arrival is under (#2092): a grove's
    /// alone. The woods plant them ([`super::woods`]).
    pub fn trees(&self) -> Vec<[f32; 2]> {
        self.layout.trees(self.landing, self.way, &self.stands)
    }

    /// A forecourt at `landing` looking `toward` its landmark, its things
    /// standing nowhere in particular: for tests of what is sited round one.
    #[cfg(test)]
    pub(super) const fn looking(landing: [f32; 2], toward: [f32; 2], pitch: f32) -> Self {
        Self {
            landing,
            toward,
            way: toward,
            pitch,
            score: 0.0,
            layout: Layout::Forecourt,
            stands: Stands {
                gate: (landing, 0.0),
                monument: (landing, 0.0),
                banner: (landing, 0.0),
            },
        }
    }

    /// The landing's facing in the spawn's degrees: a pose facing
    /// `(dx, dz)` turns by `atan2(-dx, -dz)` (`player::spawn_facing`).
    pub fn yaw_deg(&self) -> f32 {
        libm::atan2f(-self.toward[0], -self.toward[1]).to_degrees()
    }

    /// Whether a building standing at `at` on ground of `radius` shows in
    /// the arrival's first frame (#1778): no more than [`FRAME_HALF`] off the
    /// view's heading from the camera's eye, within [`FRAME_REACH`] of it,
    /// and in sight of [`FRAMED_UP`] metres over its ground, read as the
    /// landmark is.
    pub fn frames(&self, probe: &TerrainProbe, at: [f32; 2], radius: f32) -> bool {
        self.shows(probe, at, probe.height_between(at) + FRAMED_UP, radius)
    }

    /// Whether the point `y` metres up, over `at` on ground of `radius`,
    /// shows in the arrival's first frame: [`Self::frames`] at the height
    /// asked - a sea stack shows from the water up (#1781).
    pub fn shows(&self, probe: &TerrainProbe, at: [f32; 2], y: f32, radius: f32) -> bool {
        let eye = camera_eye(probe, self.landing, self.toward, self.pitch);
        let (dx, dz) = (at[0] - eye[0], at[1] - eye[2]);
        let far = (dx * dx + dz * dz).sqrt();
        far > radius
            && far <= FRAME_REACH
            && dx * self.toward[0] + dz * self.toward[1] >= far * libm::cosf(FRAME_HALF)
            && in_sight(probe, eye, at, y, radius)
    }

    /// What the settlement keeps clear for it, as `(position, radius)`: the
    /// forecourt's ground, what stands there, and the way down to the
    /// landmark standing at `landmark` on ground of `radius` - discs [`CORRIDOR_HALF`] round,
    /// overlapping, from the forecourt's edge to the landmark's.
    pub fn keep_outs(&self, landmark: [f32; 2], radius: f32) -> Vec<([f32; 2], f32)> {
        let mut keep = vec![(self.landing, FORECOURT)];
        keep.extend(self.stands.all());
        let (dx, dz) = (landmark[0] - self.landing[0], landmark[1] - self.landing[1]);
        let length = (dx * dx + dz * dz).sqrt();
        let run = length - radius - FORECOURT;
        if run > 0.0 {
            let steps = (run / CORRIDOR_HALF).ceil() as usize;
            for step in 0..=steps {
                let along = FORECOURT + run * step as f32 / steps as f32;
                keep.push((
                    [
                        self.landing[0] + self.way[0] * along,
                        self.landing[1] + self.way[1] * along,
                    ],
                    CORRIDOR_HALF,
                ));
            }
        }
        keep
    }
}

/// The arrival camera's eye over a landing at `landing` looking `toward`
/// at `pitch`, `[x, y, z]`: the orbit's rest radius behind the body and up
/// by the pitch, the body [`FOCUS_UP`] over the probe's ground.
fn camera_eye(probe: &TerrainProbe, landing: [f32; 2], toward: [f32; 2], pitch: f32) -> [f32; 3] {
    let radius = crate::config::camera::ORBIT_RADIUS;
    let back = radius * libm::cosf(pitch);
    [
        landing[0] - toward[0] * back,
        probe.height_between(landing) + FOCUS_UP + radius * libm::sinf(pitch),
        landing[1] - toward[1] * back,
    ]
}

/// The pitch the arrival camera looks down at from `landing`, looking
/// `toward` the landmark at `landmark` whose top stands at `top_y` (#1777):
/// `most` ([`Layout::most_pitch`], #2092: under the orbit's rest pitch, which
/// shows no sky) where the top shows there [`TOP_MARGIN`] under the frame's
/// top edge, else a step lower until it does, else
/// [`MIN_PITCH`] - a landmark that tall shows cut. The frame's top edge is
/// half the lens's height above the camera's line of sight.
pub fn arrival_pitch(
    probe: &TerrainProbe,
    landing: [f32; 2],
    toward: [f32; 2],
    landmark: [f32; 2],
    top_y: f32,
    most: f32,
) -> f32 {
    let half_lens = crate::camera::perspective_lens().fov * 0.5;
    let mut pitch = most;
    while pitch > MIN_PITCH {
        let eye = camera_eye(probe, landing, toward, pitch);
        let (dx, dz) = (landmark[0] - eye[0], landmark[1] - eye[2]);
        let across = (dx * dx + dz * dz).sqrt();
        if libm::atan2f(top_y - eye[1], across) <= half_lens - pitch - TOP_MARGIN {
            return pitch;
        }
        pitch -= PITCH_STEP;
    }
    MIN_PITCH
}

/// The pitch an arrival at `landing` facing `yaw_deg` takes over `ground` -
/// the world's own, height by centred world XZ - when it was given `pitch`
/// (#2075): the same where the camera stands clear at its rest distance, else
/// steeper by [`PITCH_STEP`]s until it does.
///
/// The probe that chose the landing reads the ground every ten metres or so,
/// and a bank between two of its samples can stand where the camera wants to.
/// The orbit camera then slid in along its line until the visitor's own back
/// filled the screen, and stayed there until they walked. Looking down over
/// the bank keeps the whole distance and the same way ahead.
pub(crate) fn pitch_over_ground(
    ground: impl Fn(f32, f32) -> f32,
    landing: [f32; 2],
    yaw_deg: f32,
    pitch: f32,
) -> f32 {
    let radius = crate::config::camera::ORBIT_RADIUS;
    // The way the body faces is -Z turned by its yaw; the camera is behind.
    let yaw = yaw_deg.to_radians();
    let behind = [libm::sinf(yaw), libm::cosf(yaw)];
    let focus = ground(landing[0], landing[1]) + FOCUS_UP;
    let clear = |pitch: f32| {
        let back = radius * libm::cosf(pitch);
        let under = ground(landing[0] + behind[0] * back, landing[1] + behind[1] * back);
        focus + radius * libm::sinf(pitch) >= under + EYE_CLEARANCE + EYE_SLACK
    };
    let mut lifted = pitch;
    while lifted < MAX_LIFTED_PITCH && !clear(lifted) {
        lifted += PITCH_STEP;
    }
    lifted
}

/// Whether the probe's ground stays [`SIGHT_MARGIN`] under the line from
/// `eye` to the point `y` metres up over `target`, short of the target's own
/// ground of `radius` (#1777): read every half cell along the line, the
/// margin drawn in over [`SIGHT_RAMP`] at either end, where the line leaves
/// the camera and comes down to the target.
fn in_sight(probe: &TerrainProbe, eye: [f32; 3], target: [f32; 2], y: f32, radius: f32) -> bool {
    let (dx, dz) = (target[0] - eye[0], target[1] - eye[2]);
    let length = (dx * dx + dz * dz).sqrt();
    let reach = length - radius;
    if reach <= 0.0 {
        return true;
    }
    let steps = (reach / (probe.cell_size() * 0.5)).ceil() as usize;
    (1..=steps).all(|step| {
        let along = reach * step as f32 / steps as f32;
        let t = along / length;
        let at = [eye[0] + dx * t, eye[2] + dz * t];
        let margin = SIGHT_MARGIN * (along.min(reach - along) / SIGHT_RAMP).min(1.0);
        probe.height_between(at) + margin <= eye[1] + (y - eye[1]) * t
    })
}

/// Whether the way from `landing` to `landmark` stays out of the water,
/// read every half cell on the probe (#1777): a visitor walks it.
fn dry_way(probe: &TerrainProbe, landing: [f32; 2], landmark: [f32; 2]) -> bool {
    let (dx, dz) = (landmark[0] - landing[0], landmark[1] - landing[1]);
    let length = (dx * dx + dz * dz).sqrt();
    let steps = (length / (probe.cell_size() * 0.5)).ceil().max(1.0) as usize;
    (0..=steps).all(|step| {
        let t = step as f32 / steps as f32;
        probe.height_between([landing[0] + dx * t, landing[1] + dz * t]) > probe.water_y()
    })
}

/// Whether the ground bears each of `stands` where it is to stand (#2092):
/// dry and gentle enough that the compile leaves it there, and - but in a
/// forecourt, whose ground is read as one - level enough for its plinth on
/// `tier`, about as high as the landing, so a gate is seen and walked to, and
/// clear of the landmark.
fn bears(
    probe: &TerrainProbe,
    tier: &Tier,
    layout: Layout,
    landing: [f32; 2],
    stands: &Stands,
    subject: &Subject,
) -> bool {
    let level = probe.height_between(landing);
    stands.all().iter().all(|&(at, clear)| {
        let (dx, dz) = (at[0] - subject.at[0], at[1] - subject.at[1]);
        let ground = probe.footprint(at, clear);
        ground.is_dry()
            && ground.steepest <= tier.stand_slope()
            && (layout == Layout::Forecourt
                || ground.relief <= tier.stand_relief
                    && (probe.height_between(at) - level).abs() <= tier.stand_relief * 1.5
                    && dx * dx + dz * dz >= (clear + subject.clear) * (clear + subject.clear))
    })
}

/// The share of the ground in the first frame that is water, looked at from
/// `eye` along `toward` (#2092): read along nine bearings across the frame
/// and on seven rows down it, the rows as far apart in the picture as each
/// other, water behind a rise not counted.
fn wet_share(probe: &TerrainProbe, eye: [f32; 3], toward: [f32; 2]) -> f32 {
    const ROWS: [f32; 7] = [9.0, 12.0, 16.0, 22.0, 32.0, 50.0, 90.0];
    let mut wet = 0usize;
    for ray in -4i32..=4 {
        let turn = (ray as f32 * 7.5).to_radians();
        let (sin, cos) = (libm::sinf(turn), libm::cosf(turn));
        let way = [
            toward[0] * cos - toward[1] * sin,
            toward[1] * cos + toward[0] * sin,
        ];
        // The steepest line to the ground so far: what lies under it is
        // hidden.
        let mut skyline = f32::NEG_INFINITY;
        for far in ROWS {
            let y = probe.height_between([eye[0] + way[0] * far, eye[2] + way[1] * far]);
            let slope = (y.max(probe.water_y()) - eye[1]) / far;
            if y <= probe.water_y() && slope >= skyline {
                wet += 1;
            }
            skyline = skyline.max(slope);
        }
    }
    wet as f32 / (9 * ROWS.len()) as f32
}

/// Whether water lies off the axis of the view from `landing`, which looks
/// back along bearing `out` of [`RIM`] (#1777): along the bearings 15 and 30
/// degrees either side of the view, every 15 m from 30 m to 400 m out, as a
/// second thing in the frame to look at.
fn water_aside(probe: &TerrainProbe, landing: [f32; 2], out: usize) -> bool {
    let view = (out + RIM.len() / 2) % RIM.len();
    [1, 2, RIM.len() - 1, RIM.len() - 2].iter().any(|&turn| {
        let [dx, dz] = RIM[(view + turn) % RIM.len()];
        (2..=26).any(|step| {
            let along = 15.0 * step as f32;
            probe.height_between([landing[0] + dx * along, landing[1] + dz * along])
                <= probe.water_y()
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A probe as wide as a seeded world's, in its 10 m cells, over ground
    /// of `height` at world XZ, its water at 0.
    fn probe(height: impl Fn(f32, f32) -> f32) -> TerrainProbe {
        const GRID: usize = 96;
        const CELL: f32 = 10.0;
        let half = (GRID - 1) as f32 * CELL * 0.5;
        let data = (0..GRID * GRID)
            .map(|i| {
                let (x, z) = (i % GRID, i / GRID);
                height(x as f32 * CELL - half, z as f32 * CELL - half)
            })
            .collect();
        let map = gen_jobs::HeightmapData {
            width: GRID as u32,
            height: GRID as u32,
            scale: CELL,
            data,
        };
        TerrainProbe::new(&map, 0.0, crate::seeded_defaults::BUILD_SLOPE_LIMIT)
    }

    fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
        (a[0] - b[0]).hypot(a[1] - b[1])
    }

    /// A world that wants `layout` and no other, its trees growing anywhere.
    fn wish(layout: Layout) -> Wish {
        Wish {
            taste: Taste::only(layout),
            court: Court {
                gate: 4.0,
                monument: 2.5,
                banner: 1.0,
            },
            trees: Some(f32::INFINITY),
            gate_right: true,
        }
    }

    /// The forecourt over a landmark at `at` on ground of `radius`, `top`
    /// metres tall and `clear` metres clear round.
    fn forecourt(
        probe: &TerrainProbe,
        at: [f32; 2],
        radius: f32,
        top: f32,
        clear: f32,
    ) -> Option<Viewpoint> {
        let subject = Subject {
            at,
            radius,
            top,
            clear,
        };
        Viewpoint::choose(probe, &subject, &wish(Layout::Forecourt))
    }

    /// On level, dry ground the viewpoint stands at the distance its
    /// landmark asks for - [`VIEW_PER_HEIGHT`] times its height here -
    /// looking at it, and its yaw turns the spawn's body that way.
    #[test]
    fn on_level_ground_it_stands_at_the_distance_asked_looking_at_the_landmark() {
        let probe = probe(|_, _| 10.0);
        let landmark = [30.0, -20.0];
        let view = forecourt(&probe, landmark, 8.0, 20.0, 10.0).expect("level ground fits");
        let far = distance(view.landing, landmark);
        assert!((far - 20.0 * VIEW_PER_HEIGHT).abs() < 1e-3, "{far} m");
        let to = [
            (landmark[0] - view.landing[0]) / far,
            (landmark[1] - view.landing[1]) / far,
        ];
        assert!(distance(view.toward, to) < 1e-5, "{:?}", view.toward);
        let facing = crate::player::spawn_facing(view.yaw_deg()) * bevy::math::Vec3::NEG_Z;
        assert!(distance([facing.x, facing.z], to) < 1e-4, "{facing}");
        // A landmark the minimum asks more of stands no nearer.
        let small = forecourt(&probe, landmark, 2.0, 3.0, 4.0).expect("level ground fits");
        assert!((distance(small.landing, landmark) - MIN_VIEW).abs() < 1e-3);
    }

    /// A ridge across the view on the first-tried bearings (RIM's first
    /// points +Z) turns the viewpoint to one it does not stand behind.
    #[test]
    fn a_ridge_in_the_way_turns_it_to_a_clear_bearing() {
        let open =
            forecourt(&probe(|_, _| 10.0), [0.0, 0.0], 8.0, 20.0, 10.0).expect("level ground fits");
        assert!(open.landing[1] > 50.0, "{:?}", open.landing);
        let ridged = probe(|_, z| {
            if (30.0..=50.0).contains(&z) {
                40.0
            } else {
                10.0
            }
        });
        let view = forecourt(&ridged, [0.0, 0.0], 8.0, 20.0, 10.0).expect("open ground fits");
        assert!(
            view.landing[1] < 30.0,
            "{:?} looks across the ridge",
            view.landing
        );
    }

    /// A way to the landmark across water is refused: the visitor walks it.
    #[test]
    fn a_way_across_water_is_refused() {
        let river = probe(|_, z| {
            if (20.0..=40.0).contains(&z) {
                -5.0
            } else {
                10.0
            }
        });
        let view = forecourt(&river, [0.0, 0.0], 8.0, 20.0, 10.0).expect("dry ground fits");
        assert!(
            view.landing[1] < 20.0,
            "{:?} looks across the river",
            view.landing
        );
        assert!(dry_way(&river, view.landing, [0.0, 0.0]));
        // An island ringed by water has no viewpoint at all.
        let moat = probe(|x, z| {
            if (20.0..=200.0).contains(&x.hypot(z)) {
                -5.0
            } else {
                10.0
            }
        });
        assert_eq!(forecourt(&moat, [0.0, 0.0], 8.0, 20.0, 10.0), None);
    }

    /// The gentler tier is the viewpoint only where the level one finds no
    /// site: a slope everywhere steeper than the level tier allows, and no
    /// steeper than the gentler - and its site scores [`TIER_COST`] under the
    /// level tier's.
    #[test]
    fn the_gentler_tier_is_taken_only_where_no_level_ground_is() {
        let slope = probe(|x, _| 100.0 + 0.18 * x);
        let subject = Subject {
            at: [0.0, 0.0],
            radius: 8.0,
            top: 20.0,
            clear: 10.0,
        };
        let on = |probe: &TerrainProbe, tier: &Tier| {
            let layout = Layout::Forecourt;
            Viewpoint::choose_on(probe, &subject, &wish(layout), layout, tier)
        };
        let ask = |tier: &Tier| on(&slope, tier);
        assert_eq!(ask(&TIERS[0]), None);
        let gentle = ask(&TIERS[1]).expect("the gentler tier fits the slope");
        // Scored a point under a level site (#1778).
        assert_eq!(
            forecourt(&slope, [0.0, 0.0], 8.0, 20.0, 10.0),
            Some(Viewpoint {
                score: gentle.score - TIER_COST,
                ..gentle
            })
        );
        let level = probe(|_, _| 10.0);
        assert_eq!(
            forecourt(&level, [0.0, 0.0], 8.0, 20.0, 10.0),
            on(&level, &TIERS[0])
        );
    }

    /// The keep-outs hold the forecourt and the view down to the
    /// landmark's own ground, and nothing beside the view past the
    /// forecourt.
    #[test]
    fn its_keep_outs_hold_the_forecourt_and_the_view() {
        let view = Viewpoint::looking([0.0, 80.0], [0.0, -1.0], 0.3);
        let keep = view.keep_outs([0.0, 0.0], 12.0);
        let kept = |at: [f32; 2]| keep.iter().any(|&(c, r)| distance(at, c) <= r);
        for [dx, dz] in RIM {
            let at = [dx * (FORECOURT - 0.5), 80.0 + dz * (FORECOURT - 0.5)];
            assert!(kept(at), "{at:?} in the forecourt is not kept");
        }
        // Discs a corridor's half apart hold all but the scallops at its
        // edges between them.
        for step in 0..=136 {
            let z = 80.0 - step as f32 * 0.5;
            for x in [-0.8, 0.0, 0.8].map(|share| share * CORRIDOR_HALF) {
                assert!(kept([x, z]), "({x}, {z}) on the view is not kept");
            }
        }
        for z in [60.0, 40.0, 20.0] {
            for x in [CORRIDOR_HALF + 1.0, -CORRIDOR_HALF - 1.0] {
                assert!(!kept([x, z]), "({x}, {z}) beside the view is kept");
            }
        }
    }

    /// The arrival pitch is the highest of the orbit's rest and the steps
    /// under it that shows the landmark's top under the frame's top edge,
    /// the lower the taller the landmark, and [`MIN_PITCH`] where none does.
    #[test]
    fn the_arrival_pitch_shows_the_top_under_the_frame() {
        let probe = probe(|_, _| 10.0);
        let (landing, toward, landmark) = ([0.0, 70.0], [0.0, -1.0], [0.0, 0.0]);
        let half_lens = crate::camera::perspective_lens().fov * 0.5;
        let shows = |pitch: f32, top_y: f32| {
            let eye = camera_eye(&probe, landing, toward, pitch);
            libm::atan2f(top_y - eye[1], eye[2] - landmark[1]) <= half_lens - pitch - TOP_MARGIN
        };
        let rest = crate::config::camera::ORBIT_PITCH;
        let mut last = rest;
        for top in [0.5, 5.0, 12.0, 20.0, 60.0] {
            let pitch = arrival_pitch(&probe, landing, toward, landmark, 10.0 + top, rest);
            assert!(pitch <= last, "{top} m: {pitch} over {last}");
            if pitch > MIN_PITCH {
                assert!(
                    shows(pitch, 10.0 + top),
                    "{top} m: the top is cut at {pitch}"
                );
            }
            if pitch < rest {
                assert!(
                    !shows(pitch + PITCH_STEP, 10.0 + top),
                    "{top} m: {pitch} is lower than it needs"
                );
            }
            last = pitch;
        }
        assert_eq!(
            arrival_pitch(&probe, landing, toward, landmark, 10.5, rest),
            rest
        );
        assert_eq!(
            arrival_pitch(&probe, landing, toward, landmark, 400.0, rest),
            MIN_PITCH
        );
    }

    /// #2075: a bank behind the landing lifts the arrival camera over it, by
    /// no more than it needs, whichever way the body faces; open ground
    /// leaves the pitch as it was given, and one no pitch clears stops at
    /// the steepest.
    #[test]
    fn a_bank_behind_the_landing_lifts_the_camera_over_it() {
        for yaw_deg in [0.0_f32, 90.0, -135.0] {
            let yaw = yaw_deg.to_radians();
            let bank = |high: f32| {
                move |x: f32, z: f32| {
                    let behind = x * yaw.sin() + z * yaw.cos();
                    if behind > 6.0 { 10.0 + high } else { 10.0 }
                }
            };
            let over =
                |high: f32, pitch: f32| pitch_over_ground(bank(high), [0.0, 0.0], yaw_deg, pitch);
            assert_eq!(over(0.0, 0.1), 0.1, "open ground");
            assert_eq!(over(-4.0, 0.1), 0.1, "a fall behind it");
            assert_eq!(over(3.0, 0.4), 0.4, "already over it");
            let lifted = over(3.0, 0.1);
            let eye = FOCUS_UP + crate::config::camera::ORBIT_RADIUS * lifted.sin();
            assert!(
                eye >= 3.0 + EYE_CLEARANCE + EYE_SLACK,
                "{lifted} at {eye} m"
            );
            let less = FOCUS_UP + crate::config::camera::ORBIT_RADIUS * (lifted - PITCH_STEP).sin();
            assert!(
                less < 3.0 + EYE_CLEARANCE + EYE_SLACK,
                "{lifted} is more than it needs"
            );
            let wall = pitch_over_ground(
                |x, z| if x.hypot(z) > 1.0 { 500.0 } else { 10.0 },
                [0.0, 0.0],
                yaw_deg,
                0.1,
            );
            assert!(
                (MAX_LIFTED_PITCH..MAX_LIFTED_PITCH + PITCH_STEP).contains(&wall),
                "{wall}"
            );
        }
    }

    /// #2075 across seeded worlds, on the ground they are drawn with: the
    /// arrival camera stands its whole rest distance behind the visitor, and
    /// still does once the body has settled a little.
    #[test]
    fn every_arrival_keeps_its_camera_at_its_distance() {
        use bevy::math::{Quat, Vec3};
        const SEEDS: u64 = 48;
        // Beside the numbered seeds, the newcomer it was seen on.
        let seen = crate::seeded_defaults::fnv1a_64("did:plc:newcomer222222222222222a");
        let next = std::sync::atomic::AtomicU64::new(0);
        let views = std::sync::atomic::AtomicU64::new(0);
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    loop {
                        let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if n > SEEDS {
                            break;
                        }
                        let seed = if n == SEEDS { seen } else { n };
                        let record = crate::seeded_defaults::room::build::build_room_with_source(
                            seed,
                            "did:plc:arrival",
                            None,
                        );
                        let terrain = crate::terrain::rebuild_terrain_for_record(&record);
                        let landing = crate::world_builder::compile::landing_on(&record, &terrain)
                            .expect("a seeded world has a landing");
                        let Some(pitch) = landing.pitch_deg else {
                            continue;
                        };
                        views.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let [x, z] = landing.pos.0;
                        let facing = crate::player::spawn_facing(landing.yaw_deg.0);
                        let yaw = crate::camera::yaw_behind(facing).expect("a level facing");
                        let turn = Quat::from_rotation_y(yaw)
                            * Quat::from_rotation_x(-pitch.0.to_radians());
                        let rest = crate::config::camera::ORBIT_RADIUS;
                        for up in [FOCUS_UP, FOCUS_UP - 0.2] {
                            let focus = Vec3::new(x, terrain.world_height_at(x, z) + up, z);
                            let at = crate::camera::clear_of_terrain(
                                focus,
                                focus + turn * Vec3::new(0.0, 0.0, rest),
                                &crate::state::LocalSettings::default(),
                                &terrain,
                                None,
                            );
                            assert!(
                                at.distance(focus) > rest - 0.01,
                                "seed {seed}: the camera is held {} m off",
                                at.distance(focus)
                            );
                        }
                    }
                });
            }
        });
        assert!(
            views.into_inner() > SEEDS / 2,
            "few seeded worlds have a viewpoint"
        );
    }

    /// The line of sight clears the probe's ground by [`SIGHT_MARGIN`] along
    /// its middle, the margin drawn in where it comes down to the target.
    #[test]
    fn a_line_of_sight_keeps_its_margin_but_at_its_ends() {
        let row =
            |at: f32, high: f32| probe(move |_, z| if (z - at).abs() < 1.0 { high } else { 10.0 });
        let (eye, target) = ([5.0, 16.0, 95.0], [5.0, 5.0]);
        assert!(in_sight(&row(45.0, 13.5), eye, target, 16.0, 0.0));
        assert!(!in_sight(&row(45.0, 15.0), eye, target, 16.0, 0.0));
        assert!(!in_sight(&row(45.0, 17.0), eye, target, 16.0, 0.0));
        // Five metres short of the target's ground, a third of the margin.
        assert!(in_sight(&row(15.0, 15.0), eye, target, 16.0, 5.0));
    }

    /// #1778: a building shows in the first frame ahead of the camera, in
    /// sight and within reach - not behind it, off to the side, past its
    /// reach, nor behind a ridge.
    #[test]
    fn a_building_ahead_and_in_sight_shows_in_the_first_frame() {
        let level = probe(|_, _| 10.0);
        let view = Viewpoint::looking([0.0, 80.0], [0.0, -1.0], 0.3);
        assert!(view.frames(&level, [10.0, 20.0], 5.0), "ahead");
        assert!(!view.frames(&level, [0.0, 120.0], 5.0), "behind");
        assert!(!view.frames(&level, [80.0, 60.0], 5.0), "off to the side");
        assert!(!view.frames(&level, [0.0, -180.0], 5.0), "past its reach");
        let ridged = probe(|_, z| {
            if (30.0..=50.0).contains(&z) {
                40.0
            } else {
                10.0
            }
        });
        assert!(!view.frames(&ridged, [0.0, 0.0], 5.0), "behind a ridge");
    }

    /// For every layout and every gate and monument of every theme's pools
    /// (#1777, #1783, #2092): each thing stands outside the view down to the
    /// landmark and clear of the others and of the visitor, turned to face
    /// them; the look is at the landmark or the seeder's turn past it; and
    /// the gate is in the first frame, whole to its middle, or a few steps
    /// behind the visitor.
    #[test]
    fn every_layout_leaves_the_view_open_and_shows_its_gate() {
        use super::super::layout::{GATE_BEHIND, LOOK_ASIDE_DEG};
        use super::super::{GatewaySpot, MonumentSpot, gateway, monument};
        let banner = crate::catalogue::by_slug("world_banner")
            .expect("the world's banner")
            .footprint()
            .clearance;
        let level = probe(|_, _| 10.0);
        // The frame's half width: the game is judged on 16:9.
        let half = ((crate::camera::perspective_lens().fov * 0.5).tan() * 16.0 / 9.0).atan();
        for theme in crate::seeded_defaults::ThemeArchetype::ALL {
            for gate in gateway::gateway_pool(theme) {
                for stone in monument::monument_pool(theme) {
                    let court = Court {
                        gate: gate.footprint().clearance,
                        monument: stone.footprint().clearance,
                        banner,
                    };
                    for layout in Layout::ALL {
                        for (k, right) in [(0, true), (5, false), (13, true), (22, false)] {
                            let tag = format!("{theme:?} {layout:?} bearing {k} right {right}");
                            let way = [-RIM[k][0], -RIM[k][1]];
                            let landing = [40.0 - way[0] * 70.0, -10.0 - way[1] * 70.0];
                            let toward = layout.look(way, right);
                            let view = Viewpoint {
                                toward,
                                way,
                                layout,
                                stands: layout.stands(landing, way, right, &court),
                                pitch: layout.most_pitch(),
                                ..Viewpoint::looking(landing, toward, 0.0)
                            };
                            check(&level, &view, half, &tag);
                        }
                    }
                }
            }
        }

        fn check(probe: &TerrainProbe, view: &Viewpoint, half: f32, tag: &str) {
            let across = |a: [f32; 2], b: [f32; 2]| a[0] * b[1] - a[1] * b[0];
            let turned = across(view.way, view.toward).asin().to_degrees().abs();
            assert!(
                turned < 1e-2 || (turned - LOOK_ASIDE_DEG).abs() < 1e-2,
                "{tag}: turned {turned}"
            );
            for (at, clear) in view.stands.all() {
                let off = across([at[0] - view.landing[0], at[1] - view.landing[1]], view.way);
                assert!(off.abs() >= CORRIDOR_HALF + clear - 1e-3, "{tag}: {off}");
            }
            let [a, b, c] = view.stands.all();
            for (one, other) in [(a, b), (a, c), (b, c)] {
                assert!(distance(one.0, other.0) > one.1 + other.1, "{tag}");
            }
            for tree in view.trees() {
                assert!(distance(tree, view.landing) > 6.0, "{tag}: a tree on them");
                for (at, clear) in view.stands.all() {
                    assert!(distance(tree, at) > clear + 1.0, "{tag}: a tree in it");
                }
            }
            assert_eq!(
                view.trees().is_empty(),
                view.layout != Layout::Grove,
                "{tag}"
            );
            let gate = GatewaySpot::at_viewpoint(view);
            assert_eq!(gate.landing, view.landing);
            assert_eq!(gate.landing_yaw_deg, view.yaw_deg());
            let stone = MonumentSpot::at_viewpoint(view);
            let banner = MonumentSpot::banner_at_viewpoint(view);
            for (at, yaw) in [
                (gate.offset, gate.yaw_rad),
                (stone.offset, stone.yaw_rad),
                (banner.offset, banner.yaw_rad),
            ] {
                let far = distance(at, view.landing);
                let to = [
                    (view.landing[0] - at[0]) / far,
                    (view.landing[1] - at[1]) / far,
                ];
                assert!(
                    -yaw.sin() * to[0] - yaw.cos() * to[1] > 0.999,
                    "{tag}: turned away"
                );
            }
            // The gate: how far its middle stands off the middle of the frame.
            let eye = camera_eye(probe, view.landing, view.toward, view.pitch);
            let to = [gate.offset[0] - eye[0], gate.offset[1] - eye[2]];
            let on = to[0] * view.toward[0] + to[1] * view.toward[1];
            let off = across(to, view.toward).abs().atan2(on);
            assert!(
                off < half || distance(gate.offset, view.landing) <= GATE_BEHIND,
                "{tag}: the gate is {} degrees off and {} m away",
                off.to_degrees(),
                distance(gate.offset, view.landing)
            );
        }
    }

    /// Each layout is offered where the ground bears it, and only there
    /// (#2092): level land has no height and no shore, a hill over a plain a
    /// height, a coast a shore, and a world without trees no grove.
    #[test]
    fn a_layout_is_offered_only_where_the_ground_bears_it() {
        let subject = Subject {
            at: [0.0, 0.0],
            radius: 8.0,
            top: 14.0,
            clear: 9.0,
        };
        let on = |probe: &TerrainProbe, layout| Viewpoint::choose(probe, &subject, &wish(layout));
        let level = probe(|_, _| 10.0);
        for (layout, offered) in [
            (Layout::Forecourt, true),
            (Layout::Foot, true),
            (Layout::Rise, false),
            (Layout::Shore, false),
            (Layout::Grove, true),
        ] {
            let found = on(&level, layout);
            assert_eq!(found.is_some(), offered, "{layout:?} on level land");
            assert!(found.is_none_or(|view| view.layout == layout));
        }
        let bare = Wish {
            trees: None,
            ..wish(Layout::Grove)
        };
        assert_eq!(Viewpoint::choose(&level, &subject, &bare), None);

        // A hillside over the landmark's plain, three metres up in twenty.
        let hill = probe(|_, z| 10.0 + 0.15 * z.max(0.0));
        let height = on(&hill, Layout::Rise).expect("a height over the plain");
        assert!(hill.height_between(height.landing) >= 10.0 + RISE_UP);

        // The sea east of x = 30, its bank low enough to see it over: the water is on the side it looks to.
        let coast = probe(|x, _| if x > 30.0 { -4.0 } else { 2.5 });
        let shore = on(&coast, Layout::Shore).expect("a shore by the sea");
        let over = shore.toward[0] - shore.way[0];
        assert!(over > 0.0, "{shore:?} looks inland");
        assert!(shore.stands.all().iter().all(|(at, _)| at[0] < 30.0));

        // The foot stands far nearer than the forecourt.
        let far = |layout| {
            let view = on(&level, layout).expect("level ground fits");
            distance(view.landing, subject.at)
        };
        assert!(far(Layout::Foot) < 0.6 * far(Layout::Forecourt));
    }

    /// #2092 over the seeded worlds 0 to 299: every world that has a
    /// viewpoint arrives by a way it always arrives by; each way comes up in
    /// 8 to 40 worlds of 100; the visitor stands on dry and gentle ground,
    /// inside no building, tree or rock; and the gate is in the first frame
    /// or a few steps behind.
    #[test]
    fn every_seeded_arrival_is_clear_and_shows_its_gate() {
        use super::super::layout::GATE_BEHIND;
        use std::sync::atomic::{AtomicU64, Ordering};
        const SEEDS: u64 = 300;
        let next = AtomicU64::new(0);
        let counts = std::sync::Mutex::new([0usize; Layout::ALL.len()]);
        let all_wrong = std::sync::Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    loop {
                        let seed = next.fetch_add(1, Ordering::Relaxed);
                        if seed >= SEEDS {
                            break;
                        }
                        let mut wrong = Vec::new();
                        let layout = arrives(seed, &mut wrong);
                        all_wrong.lock().expect("one list at a time").extend(wrong);
                        if let Some(layout) = layout {
                            counts.lock().expect("one count at a time")[layout as usize] += 1;
                        }
                    }
                });
            }
        });
        let wrong = all_wrong.into_inner().expect("listed");
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        let counts = counts.into_inner().expect("counted");
        let all: usize = counts.iter().sum();
        assert!(all > 270, "only {all} of {SEEDS} arrive at a viewpoint");
        for (layout, count) in Layout::ALL.into_iter().zip(counts) {
            let share = 100.0 * count as f32 / all as f32;
            assert!(
                (8.0..=40.0).contains(&share),
                "{layout:?}: {share} worlds of 100, {counts:?}"
            );
        }

        /// How the world of `seed` arrives, what is wrong there added to
        /// `wrong`; `None` for one with no viewpoint.
        fn arrives(seed: u64, wrong: &mut Vec<String>) -> Option<Layout> {
            use crate::seeded_defaults::room::build::build_room_planned;
            let (record, plan) = build_room_planned(seed, "did:plc:arrival", None);
            let view = plan.viewpoint?;
            let mut must = |holds: bool, what: String| {
                if !holds {
                    wrong.push(format!("seed {seed}, {}: {what}", view.layout.label()));
                }
            };
            if seed.is_multiple_of(25) {
                let (_, again) = build_room_planned(seed, "did:plc:other", None);
                must(again.viewpoint == Some(view), "another arrival".into());
            }
            let terrain = crate::terrain::rebuild_terrain_for_record(&record);
            let landing = crate::world_builder::compile::landing_on(&record, &terrain)
                .expect("a seeded world has a landing");
            let at = landing.pos.0;
            let slope = terrain.normal_at(at[0], at[1]).y.acos().to_degrees();
            must(slope < 25.0, format!("set down on {slope} degrees"));
            for cluster in &plan.clusters {
                let members = cluster.landmark.iter().chain(&cluster.secondaries);
                for member in members.chain(&cluster.props) {
                    let off = distance(member.offset, view.landing) - member.ground_radius();
                    must(off > 2.0, format!("{} {off} m from them", member.slug));
                }
            }
            for (stand, clear) in view.stands.all() {
                let off = distance(stand, view.landing) - clear;
                must(off > 1.5, format!("a gate or a stone {off} m from them"));
            }
            let grown = crate::world_builder::compile::scatter_points(&record, &terrain);
            let grown: Vec<(f32, f32)> = grown.into_iter().flatten().flatten().collect();
            let nearest = |to: [f32; 2]| {
                let far = grown.iter().map(|&(x, z)| distance([x, z], to));
                far.fold(f32::INFINITY, f32::min)
            };
            must(nearest(at) >= 3.0, "a tree or a rock on the landing".into());
            // A grove's own trees grow, whatever its ground is covered with,
            // but for those on the settlement's own ground.
            let trees = view.trees();
            let stand = trees.iter().filter(|tree| nearest(**tree) < 1.5).count();
            must(
                trees.is_empty() || stand >= 4,
                format!("{stand} trees of {}", trees.len()),
            );
            // Where the compile stands the gate, which it walks off steep and
            // wet ground the probe did not show.
            let gate = gate_stands(&record, &terrain);
            let far = distance(gate, at);
            must(
                off_the_frame(&view, gate) < 0.0 || far <= GATE_BEHIND + 6.0,
                format!("the gate out of the frame, {far} m away"),
            );
            Some(view.layout)
        }

        /// Where the compile stands `record`'s gate over `terrain`.
        fn gate_stands(
            record: &crate::pds::RoomRecord,
            terrain: &crate::terrain::FinishedHeightMap,
        ) -> [f32; 2] {
            use crate::world_builder::{
                AnchorGround, compile::drawn_water, snapped_absolute_anchor,
            };
            let water = drawn_water(record, Some(terrain));
            let ground = AnchorGround::new(terrain, &water);
            record
                .placements
                .iter()
                .find_map(|placement| match placement {
                    crate::pds::Placement::Absolute {
                        generator_ref,
                        transform,
                        avoid_water_clearance,
                        size,
                        ..
                    } if generator_ref == "social_gateway" => {
                        let clear = avoid_water_clearance.0 * size.0;
                        let at =
                            snapped_absolute_anchor(&ground, generator_ref, transform, true, clear);
                        Some([at.x, at.z])
                    }
                    _ => None,
                })
                .expect("a seeded world has a gate")
        }

        /// How far outside the first frame's edge `at` stands (rad), under
        /// nought inside it.
        fn off_the_frame(view: &Viewpoint, at: [f32; 2]) -> f32 {
            let back = crate::config::camera::ORBIT_RADIUS * view.pitch.cos();
            let to = [
                at[0] - view.landing[0] + view.toward[0] * back,
                at[1] - view.landing[1] + view.toward[1] * back,
            ];
            let on = to[0] * view.toward[0] + to[1] * view.toward[1];
            let off = (to[0] * view.toward[1] - to[1] * view.toward[0]).abs();
            let half = ((crate::camera::perspective_lens().fov * 0.5).tan() * 16.0 / 9.0).atan();
            off.atan2(on) - half
        }
    }
}
