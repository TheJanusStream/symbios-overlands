//! Arrival at a viewpoint (#1777) - where a seeded world's visitor lands:
//! out at the edge of its place, looking at its landmark across a clear
//! view.
//!
//! The land and the plan of the place decide where that is
//! ([`super::town`]), each knowing its own best picture: down a main street,
//! over a harbour, up at a castle. This module says what comes with it:
//!
//! - **What it looks like** in one of five [`Layout`]s (#2092): where the
//!   gate, the monument and the banner stand round the visitor.
//! - **What keeps clear for it** ([`Viewpoint::keep_outs`]): the ground of
//!   the forecourt and the view down to the landmark.
//! - **How far down its camera looks** ([`arrival_pitch`]): the orbit
//!   camera's rest pitch frames nothing above its own eye, so a landmark
//!   more than about six metres tall was cut off at any distance. The
//!   landing carries the pitch that shows the landmark's top under the
//!   frame's edge.
//! - **What its first frame shows** ([`Viewpoint::frames`],
//!   [`Viewpoint::shows`]), which the signature feature, a lake and the
//!   woods are sited by.
//!
//! The probe cannot see everything the compile does: a landing can stand
//! where the full map has water, or a steep spot the probe smooths away. The
//! compile walks it off as it walks a landmark off, and turns it to face the
//! landmark where that stands (`world_builder::compile::landing_on`).
//!
//! Every decision here reads the probe with plain arithmetic and libm's
//! trigonometry (#1132), and the landmark's height comes in rounded to the
//! decimetre (`settlement::landmark_top`), so every peer has the same
//! viewpoint - but for a landmark whose measured height falls within a hair
//! of a rounding step.

use crate::grounds::view::{EYE_CLEARANCE, EYE_SLACK, FOCUS_UP, PITCH_STEP};
#[cfg(test)]
use crate::grounds::view::{MAX_LIFTED_PITCH, pitch_over_ground};

use super::layout::{Layout, Stands};
use super::siting::TerrainProbe;

/// The radius of the forecourt's ground (m): the landing, its gate, its
/// monument and its banner ([`super::GatewaySpot::at_viewpoint`],
/// [`super::MonumentSpot::at_viewpoint`],
/// [`super::MonumentSpot::banner_at_viewpoint`]) and the room to stand
/// about them.
pub const FORECOURT: f32 = 14.0;

/// The radius of the spot the visitor is set down on (m).
pub(super) const LANDING_SPOT: f32 = 4.0;

/// How far the probe's ground stays under a line of sight (m): the full
/// map's ground wanders a metre or two either side of the probe's between
/// its samples, and up to several metres on broken ground.
const SIGHT_MARGIN: f32 = 2.0;

/// How far along a line of sight from either end [`SIGHT_MARGIN`] grows
/// to its whole (m): the line starts at the camera's eye a few metres over
/// the ground and comes down to the landmark's own.
const SIGHT_RAMP: f32 = 15.0;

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

/// How far under the frame's top edge the landmark's top stays (rad, 2
/// degrees).
const TOP_MARGIN: f32 = 0.035;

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
    /// Which way it arrives (#2092), and where its gate, its monument and
    /// its banner stand.
    pub layout: Layout,
    pub stands: Stands,
}

impl Viewpoint {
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
            layout: Layout::Forecourt,
            stands: Stands {
                gate: (landing, 0.0),
                monument: (landing, 0.0),
                banner: (landing, 0.0),
            },
        }
    }

    /// The landing's facing in the spawn's degrees: a pose facing
    /// `(dx, dz)` turns by `atan2(-dx, -dz)` (`pds::room::spawn_facing`).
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
    let radius = crate::basis::view::ORBIT_RADIUS;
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
    let half_lens = crate::basis::view::LENS_FOV * 0.5;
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

/// Where a visitor who is to land at `at` looking `way` stands so that the
/// ground behind them leaves the camera room at `pitch`: there, or a few
/// steps ahead. The probe reads its ground every few metres; what stands
/// between two of its samples the compile's lifted look is for.
pub fn with_room_behind(probe: &TerrainProbe, at: [f32; 2], way: [f32; 2], pitch: f32) -> [f32; 2] {
    let dry = probe.water_y() + 1.0;
    (0..=STEPS_AHEAD)
        .map(|step| {
            let ahead = step as f32 * 2.0;
            [at[0] + way[0] * ahead, at[1] + way[1] * ahead]
        })
        .filter(|&spot| spot == at || probe.height_between(spot) > dry)
        .find(|&spot| {
            let eye = camera_eye(probe, spot, way, pitch);
            [0.35, 0.7, 1.0].into_iter().all(|t| {
                let behind = [
                    spot[0] + (eye[0] - spot[0]) * t,
                    spot[1] + (eye[2] - spot[1]) * t,
                ];
                let focus = probe.height_between(spot) + FOCUS_UP;
                let line = focus + (eye[1] - focus) * t;
                probe.height_between(behind) + EYE_CLEARANCE + EYE_SLACK <= line
            })
        })
        .unwrap_or(at)
}

/// How many steps of two metres [`with_room_behind`] goes ahead at the most.
const STEPS_AHEAD: usize = 8;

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::room::siting::RIM;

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
        TerrainProbe::new(&map, 0.0)
    }

    fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
        (a[0] - b[0]).hypot(a[1] - b[1])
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
        let half_lens = crate::basis::view::LENS_FOV * 0.5;
        let shows = |pitch: f32, top_y: f32| {
            let eye = camera_eye(&probe, landing, toward, pitch);
            libm::atan2f(top_y - eye[1], eye[2] - landmark[1]) <= half_lens - pitch - TOP_MARGIN
        };
        let rest = crate::basis::view::ORBIT_PITCH;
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
            let eye = FOCUS_UP + crate::basis::view::ORBIT_RADIUS * lifted.sin();
            assert!(
                eye >= 3.0 + EYE_CLEARANCE + EYE_SLACK,
                "{lifted} at {eye} m"
            );
            let less = FOCUS_UP + crate::basis::view::ORBIT_RADIUS * (lifted - PITCH_STEP).sin();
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
}
