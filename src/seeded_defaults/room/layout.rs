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
//! A world's seed gives it a [`Taste`] for each, and
//! [`Viewpoint::choose`](super::Viewpoint::choose) takes the layout whose
//! best site scores most with it: a layout is offered only where the ground
//! bears it, and a fine site can outdo a stronger taste. Nothing new stands
//! at an arrival for any of them: a layout only says where things go.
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

/// How far to one side of the landmark a layout that turns its look aside
/// looks (degrees): the landmark stands at a third of the frame rather than
/// in the middle. The record does not say which layout a world has, and the
/// compile knows this exact angle for the seeder's own turn, as against one
/// an owner gave (`seeded_defaults::room::keep_off::looks_aside`): a saved
/// world depends on it, so it does not change.
pub const LOOK_ASIDE_DEG: f32 = 11.0;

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
    /// Whether the visitor looks [`LOOK_ASIDE_DEG`] past the landmark, to
    /// the side the gate is not on.
    turned: bool,
}

/// The gate stands ahead of the monument, and the banner past both, so they
/// step back from the view in turn (#1777, #1783).
const FORECOURT: Plan = Plan {
    gate: beside(6.0, 0.0),
    monument: across(3.0, 0.0),
    banner: across(10.0, 0.5),
    pitch: 0.24,
    turned: false,
};

/// The gate is behind, out of the camera's way as well as the visitor's; the
/// monument shares the frame with the landmark.
const FOOT: Plan = Plan {
    gate: beside(-7.5, 0.6),
    monument: across(7.0, 1.0),
    banner: across(-4.0, 3.0),
    pitch: 0.13,
    turned: true,
};

/// The gate and the monument are behind; the banner stands alone on the
/// brow, before the open country.
const RISE: Plan = Plan {
    gate: beside(-7.5, 0.6),
    monument: across(-8.0, 1.0),
    banner: across(9.0, 3.0),
    pitch: 0.17,
    turned: false,
};

/// Everything built in one row down the land's side of the way.
const SHORE: Plan = Plan {
    gate: beside(12.0, 0.0),
    monument: beside(27.0, 1.0),
    banner: beside(20.0, 0.5),
    pitch: 0.17,
    turned: true,
};

/// The gate among the trees, the monument out in the light past them.
const GROVE: Plan = Plan {
    gate: beside(9.0, 1.0),
    monument: across(24.0, 0.5),
    banner: across(-5.0, 2.0),
    pitch: 0.13,
    turned: false,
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

    /// The way the visitor looks, whose way to the landmark is `way` and
    /// whose gate stands on `right` of it: at the landmark, or
    /// [`LOOK_ASIDE_DEG`] past it.
    pub(super) fn look(self, way: [f32; 2], right: bool) -> [f32; 2] {
        if !self.plan().turned {
            return way;
        }
        let turn = LOOK_ASIDE_DEG.to_radians();
        let (sin, cos) = (libm::sinf(turn), libm::cosf(turn));
        let [rx, rz] = right_of(way, !right);
        [way[0] * cos + rx * sin, way[1] * cos + rz * sin]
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

/// How much a world wants each of [`Layout::ALL`]: what its best site's
/// score is raised by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Taste([f32; Layout::ALL.len()]);

/// What each of [`Layout::ALL`] is wanted by at the least: more for one few
/// grounds bear, so that over many worlds each has its share - by the survey
/// (`render --first-view 0..400`) none under 8 worlds in 100 and none over
/// 40.
const LEANING: [f32; Layout::ALL.len()] = [0.0, 0.0, 5.0, 5.5, 0.5];

/// How much further the seed raises each: more than one fine site differs
/// from a plain one, so the seed has the first word and the ground the last.
const WHIM: f32 = 4.0;

impl Taste {
    /// The taste of the world of `room_seed`.
    pub fn of(room_seed: u64) -> Self {
        let mut taste = LEANING;
        for (k, want) in taste.iter_mut().enumerate() {
            *want += WHIM * roll(room_seed, k as u64);
        }
        Self(taste)
    }

    /// For `layout` and no other: a Berlin square's plan, whose arrival is
    /// not read.
    pub fn only(layout: Layout) -> Self {
        Self(Layout::ALL.map(|other| {
            if other == layout {
                0.0
            } else {
                f32::NEG_INFINITY
            }
        }))
    }

    /// How much it wants `layout`; `None` for one it never takes.
    pub(super) fn wants(&self, layout: Layout) -> Option<f32> {
        let want = self.0[layout as usize];
        want.is_finite().then_some(want)
    }
}

/// A number of 0 to 1 for the `k`th draw of `seed`: whole numbers mixed, the
/// same on every peer.
fn roll(seed: u64, k: u64) -> f32 {
    let mut h = seed ^ 0x2092_A881_2092_A881 ^ k.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((h ^ (h >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}
