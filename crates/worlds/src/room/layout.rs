//! The ways a seeded world's visitor arrives (#2092): five layouts of the
//! same few things - the landing, the gate, the owner's monument, the
//! banner and the landmark - so that worlds do not all open with one
//! picture.
//!
//! - [`Layout::Forecourt`]: the gate on one side of the view, the monument
//!   and the banner on the other, the landmark between them.
//! - [`Layout::Foot`]: out of the gate, which stands a few steps behind, and
//!   at the landmark's foot: it fills one side of the frame.
//! - [`Layout::Rise`]: on a height, the gate behind, the ground falling away
//!   and the landmark and its settlement below in open country.
//! - [`Layout::Shore`]: beside water, which takes one side of the frame; the
//!   gate, the banner and the monument stand in a row down the other.
//! - [`Layout::Grove`]: under trees, whose trunks frame the landmark.
//!
//! The plan of a place asks for the one that suits it ([`super::town`]).
//! Nothing new stands at an arrival for any of them: a layout only says
//! where things go.
//!
//! **The gate is always found**: in the first frame, or - at the landmark's
//! foot and on a height - within [`GATE_BEHIND`] of the visitor's back, facing them, a path
//! of its own leading to it from where they stand.

use super::viewpoint::CORRIDOR_HALF;

/// A way to arrive (see the module docs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    Forecourt,
    Foot,
    Rise,
    Shore,
    Grove,
}

/// The farthest from the landing a gate out of the first frame stands (m).
pub const GATE_BEHIND: f32 = 13.0;

/// Where one thing of an arrival stands: this far along the way from the
/// landing to the landmark, and this much further aside than its footprint
/// needs to leave that way open - on the gate's side of it, or across.
#[derive(Clone, Copy, Debug)]
struct Stand {
    ahead: f32,
    aside: f32,
    across: bool,
}

/// On the gate's side of the view.
const fn beside(ahead: f32, aside: f32) -> Stand {
    Stand {
        ahead,
        aside,
        across: false,
    }
}

/// Across the view from the gate.
const fn across(ahead: f32, aside: f32) -> Stand {
    Stand {
        ahead,
        aside,
        across: true,
    }
}

/// What a layout asks for.
struct Plan {
    gate: Stand,
    monument: Stand,
    banner: Stand,
    /// The most the arrival camera looks down (rad): the lower, the more sky.
    pitch: f32,
}

/// The gate stands ahead of the monument, and the banner past both, so they
/// step back from the view in turn (#1777, #1783).
const FORECOURT: Plan = Plan {
    gate: beside(6.0, 0.0),
    monument: across(3.0, 0.0),
    banner: across(10.0, 0.5),
    pitch: 0.24,
};

/// The gate is behind, out of the camera's way as well as the visitor's; the
/// monument shares the frame with the landmark.
const FOOT: Plan = Plan {
    gate: beside(-7.5, 0.6),
    monument: across(7.0, 1.0),
    banner: across(-4.0, 3.0),
    pitch: 0.13,
};

/// The gate and the monument are behind; the banner stands alone on the
/// brow, before the open country.
const RISE: Plan = Plan {
    gate: beside(-7.5, 0.6),
    monument: across(-8.0, 1.0),
    banner: across(9.0, 3.0),
    pitch: 0.17,
};

/// Everything built in one row down the land's side of the way.
const SHORE: Plan = Plan {
    gate: beside(12.0, 0.0),
    monument: beside(27.0, 1.0),
    banner: beside(20.0, 0.5),
    pitch: 0.17,
};

/// The gate among the trees, the monument out in the light past them.
const GROVE: Plan = Plan {
    gate: beside(9.0, 1.0),
    monument: across(24.0, 0.5),
    banner: across(-5.0, 2.0),
    pitch: 0.13,
};

/// The trees a grove's arrival stands under, each this far along the way to
/// the landmark and this far aside of it (m), on the gate's side where that
/// is over nought: the nearest at the frame's edges, the rest closing in on
/// the view without crossing it. None stands near on the gate's side: a low
/// crown there hung between the camera and the gate.
const TREES: [(f32, f32); 11] = [
    (-2.0, -7.0),
    (4.5, 10.5),
    (5.5, -9.5),
    (11.0, 8.0),
    (10.0, -13.0),
    (15.5, -8.0),
    (17.0, 12.0),
    (22.0, 9.0),
    (21.0, -13.5),
    (-9.5, 13.0),
    (-9.5, -8.5),
];

/// How far a tree of a grove keeps off what stands there (m): its trunk,
/// and the room of the disc it is planted in.
const TREE_OFF: f32 = 2.5;

impl Layout {
    pub const ALL: [Layout; 5] = [
        Layout::Forecourt,
        Layout::Foot,
        Layout::Rise,
        Layout::Shore,
        Layout::Grove,
    ];

    /// The name the survey counts it by.
    pub fn label(self) -> &'static str {
        match self {
            Layout::Forecourt => "forecourt",
            Layout::Foot => "foot",
            Layout::Rise => "rise",
            Layout::Shore => "shore",
            Layout::Grove => "grove",
        }
    }

    fn plan(self) -> &'static Plan {
        match self {
            Layout::Forecourt => &FORECOURT,
            Layout::Foot => &FOOT,
            Layout::Rise => &RISE,
            Layout::Shore => &SHORE,
            Layout::Grove => &GROVE,
        }
    }

    /// The most its arrival camera looks down (rad).
    pub(super) fn most_pitch(self) -> f32 {
        self.plan().pitch
    }

    /// Where its gate, its monument and its banner stand, each with its
    /// clearance from `court`, round a landing at `landing` whose way to the
    /// landmark is `way`: the gate on the right of it, seen from the landing,
    /// where `right`.
    pub(super) fn stands(
        self,
        landing: [f32; 2],
        way: [f32; 2],
        right: bool,
        court: &Court,
    ) -> Stands {
        let plan = self.plan();
        let at = |stand: Stand, clear: f32| {
            let [rx, rz] = right_of(way, right != stand.across);
            let aside = CORRIDOR_HALF + clear + stand.aside;
            (
                [
                    landing[0] + way[0] * stand.ahead + rx * aside,
                    landing[1] + way[1] * stand.ahead + rz * aside,
                ],
                clear,
            )
        };
        Stands {
            gate: at(plan.gate, court.gate),
            monument: at(plan.monument, court.monument),
            banner: at(plan.banner, court.banner),
        }
    }

    /// Where the trees stand that its arrival is under, clear of `stands`;
    /// none for any but a grove's.
    pub(super) fn trees(self, landing: [f32; 2], way: [f32; 2], stands: &Stands) -> Vec<[f32; 2]> {
        if self != Layout::Grove {
            return Vec::new();
        }
        let ([gx, gz], _) = stands.gate;
        let right = (gz - landing[1]) * way[0] - (gx - landing[0]) * way[1] >= 0.0;
        let [rx, rz] = right_of(way, right);
        TREES
            .into_iter()
            .map(|(ahead, aside)| {
                [
                    landing[0] + way[0] * ahead + rx * aside,
                    landing[1] + way[1] * ahead + rz * aside,
                ]
            })
            .filter(|at| {
                stands.all().iter().all(|(stand, clear)| {
                    let (dx, dz) = (at[0] - stand[0], at[1] - stand[1]);
                    dx * dx + dz * dz >= (clear + TREE_OFF) * (clear + TREE_OFF)
                })
            })
            .collect()
    }
}

/// To the right of a body looking `way`, seen from above with -Z ahead - to
/// its left where not `right`.
fn right_of([x, z]: [f32; 2], right: bool) -> [f32; 2] {
    if right { [-z, x] } else { [z, -x] }
}

/// How much ground the things of an arrival keep clear, each a radius (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Court {
    pub gate: f32,
    pub monument: f32,
    pub banner: f32,
}

impl Court {
    /// What stands at the arrival of the world of `seed` in `theme`: the
    /// entries the build places there.
    pub fn of(theme: crate::seeded::ThemeArchetype, seed: u64) -> Self {
        let clear = |entry: Option<&'static dyn crate::catalogue::CatalogueEntry>| {
            entry.map_or(0.0, |entry| entry.footprint().clearance)
        };
        Self {
            gate: clear(super::gateway::gateway_entry(theme, Some(seed))),
            monument: clear(super::monument::monument_entry(theme, Some(seed))),
            banner: clear(crate::catalogue::by_slug("world_banner")),
        }
    }
}

/// Where the things of an arrival stand, each with its clearance (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stands {
    pub gate: ([f32; 2], f32),
    pub monument: ([f32; 2], f32),
    pub banner: ([f32; 2], f32),
}

impl Stands {
    pub fn all(&self) -> [([f32; 2], f32); 3] {
        [self.gate, self.monument, self.banner]
    }
}
