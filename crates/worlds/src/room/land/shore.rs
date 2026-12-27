//! Ground at the water's edge, for whatever land has a sea: level ground cut
//! off sharp where a quay stands, a basin before it deep enough for ships,
//! and a mole out into it.
//!
//! A land calls [`Draft::waterfront`] with the line its place's edge follows;
//! the place then finds the line in [`Land::shore`](super::Land::shore).

use super::{Draft, Frame, Perch, Seat, unit};
use crate::pds::LandShapeKind;
use crate::pds::types::Fp;

/// How deep the water before a quay is (m).
const BASIN: f32 = 4.2;

/// How far the ground falls from a quay's top to the basin's floor, seen from
/// above (m): what stands on the quay covers it.
pub const FALL: f32 = 4.0;

/// How far a pad is raised over whatever lay there, so that all of it lies
/// over the sea when the sea cuts it (m).
const LIFT: f32 = 45.0;

/// How deep a pad's ground is cut under the sea before it is levelled, and
/// how far under the sea its average then lies: a level reads nine places,
/// which lie so in the bay's bowl.
const SKIM: f32 = 0.2;
const SKIMMED: f32 = 0.635 * SKIM;

/// How steep a way up a hill is laid.
const GRADE: f32 = 0.25;

/// What a mole's head is made for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoleFor {
    /// The visitor, who lands there and sees the place across the water.
    Visitor,
    /// The landmark: the last thing before the sea.
    Landmark,
    /// Nothing but a light.
    Light,
}

/// A wall of land out into the water, level with the quay.
#[derive(Clone, Debug)]
pub struct Mole {
    /// From the quay to the middle of its head, world XZ.
    pub line: Vec<[f32; 2]>,
    /// Half its width, and its head's radius (m).
    pub half: f32,
    pub room: f32,
    pub made_for: MoleFor,
}

/// The water's edge a place is built along.
#[derive(Clone, Debug)]
pub struct Shore {
    /// World XZ, from the left of one who comes from the water to the right.
    pub edge: Vec<[f32; 2]>,
    /// How high the ground behind it stands over the sea (m).
    pub over: f32,
    /// How far from the edge the ground is level (m).
    pub behind: f32,
    pub mole: Option<Mole>,
}

/// Ground for a handful of houses.
#[derive(Clone, Copy, Debug)]
pub struct Hamlet {
    pub frame: Frame,
    /// The radius of its level ground (m).
    pub room: f32,
}

/// `line` moved `by` metres to the left of the way it runs: inland, of an
/// edge that runs from the left of the water's side to the right.
pub fn beside(line: &[[f32; 2]], by: f32) -> Vec<[f32; 2]> {
    let last = line.len() - 1;
    (0..=last)
        .map(|i| {
            let (a, b) = (line[i.saturating_sub(1)], line[(i + 1).min(last)]);
            let run = unit([b[0] - a[0], b[1] - a[1]]);
            [line[i][0] + run[1] * by, line[i][1] - run[0] * by]
        })
        .collect()
}

/// `line` as the smooth curve the shapes are laid along, a point every `step`
/// metres or so: what is built along a shape follows it to the hand.
pub fn curved(line: &[[f32; 2]], step: f32) -> Vec<[f32; 2]> {
    let last = line.len() - 1;
    let mut out = Vec::new();
    for i in 0..last {
        let (a, b) = (line[i.saturating_sub(1)], line[i]);
        let (c, d) = (line[i + 1], line[(i + 2).min(last)]);
        let n = ((super::apart(b, c) / step) as usize).clamp(1, 24);
        for k in 0..n {
            let t = k as f32 / n as f32;
            out.push([0, 1].map(|j: usize| {
                0.5 * (2.0 * b[j]
                    + (c[j] - a[j]) * t
                    + (2.0 * a[j] - 5.0 * b[j] + 4.0 * c[j] - d[j]) * t * t
                    + (3.0 * b[j] - a[j] - 3.0 * c[j] + d[j]) * t * t * t)
            }));
        }
    }
    out.push(line[last]);
    out
}

/// `n` points of a circle's arc round `middle`, `radius` from it, `half` a
/// turn's length either side of the way ahead: a bow whose hollow lies
/// towards the visitor.
pub fn bow(middle: [f32; 2], radius: f32, half: f32, n: usize) -> Vec<[f32; 2]> {
    (0..n)
        .map(|k| {
            let turn = (k as f32 / (n - 1) as f32 * 2.0 - 1.0) * half;
            [
                middle[0] + radius * libm::sinf(turn),
                middle[1] - radius * libm::cosf(turn),
            ]
        })
        .collect()
}

impl Draft {
    /// Ground through `points`, `width` wide, exactly `over` metres over the
    /// sea - under it, below nought - whatever lay there. Its edge is as
    /// sharp as `worn` is small, and falls over `sides` metres.
    pub(super) fn pad(
        &mut self,
        points: &[[f32; 2]],
        width: f32,
        sides: f32,
        over: f32,
        worn: f32,
    ) {
        // Raised out of the sea, all of it under what will be level; sunk to
        // a known depth; and so its average is known.
        self.lay(LandShapeKind::Hill, points, width - 4.0, 1.5, LIFT)
            .weathered = Fp(0.0);
        self.lay(
            LandShapeKind::Bay,
            points,
            width * 0.9,
            width * 0.05 + 1.0,
            SKIM,
        )
        .weathered = Fp(0.0);
        self.lay(LandShapeKind::Level, points, width, sides, over + SKIMMED)
            .weathered = Fp(worn);
    }

    /// A hill for one building at `at`, its top `up` metres over the sea, the
    /// building looking along `ahead`. Its way up is laid by [`Self::way_up`],
    /// once the ground that starts from is there.
    pub(super) fn brow(&mut self, at: [f32; 2], up: f32, ahead: [f32; 2]) -> Perch {
        let room = self.needs.landmark + 5.0;
        self.pad(&[at], 2.0 * room + 4.0, (up * 2.1).max(26.0), up, 0.85);
        Perch {
            frame: self.frame.sub(at, ahead),
            room,
            way: Vec::new(),
        }
    }

    /// The way onto `perch` from `foot`, on ground `from` metres over the
    /// sea, to its top at `up`: round the hill to `side` as far as it takes
    /// for no step of it to be steep.
    pub(super) fn way_up(
        &mut self,
        perch: &mut Perch,
        foot: [f32; 2],
        from: f32,
        up: f32,
        side: f32,
    ) {
        let at = self.frame.own(perch.frame.at);
        // The place's own ground was laid after its hill, and cut into it.
        self.firm(&[at], 2.0 * perch.room + 2.0, 24.0, up);
        let off = [foot[0] - at[0], foot[1] - at[1]];
        let far = super::apart(foot, at);
        let near = perch.room * 0.62;
        let winding = |round: f32| -> Vec<[f32; 2]> {
            (0..11)
                .map(|k| {
                    let t = k as f32 / 10.0;
                    let turn = side * round * t;
                    let (sin, cos) = (libm::sinf(turn), libm::cosf(turn));
                    let out = (far + (near - far) * t) / far;
                    [
                        at[0] + (off[0] * cos - off[1] * sin) * out,
                        at[1] + (off[0] * sin + off[1] * cos) * out,
                    ]
                })
                .collect()
        };
        let long =
            |line: &[[f32; 2]]| -> f32 { line.windows(2).map(|p| super::apart(p[0], p[1])).sum() };
        let mut round = 0.7;
        let mut line = winding(round);
        while long(&line) < (up - from).abs() / GRADE && round < 5.2 {
            round += 0.25;
            line = winding(round);
        }
        self.lay(LandShapeKind::Ramp, &line, 8.0, 11.0, 0.0)
            .weathered = Fp(0.1);
        perch.way = curved(&line, 7.0)
            .iter()
            .map(|&p| self.frame.out(p))
            .collect();
    }

    /// Level ground for the place along the water: `edge` runs from the left
    /// of one who comes from the water to the right, the ground reaches
    /// `behind` metres inland of it, `over` the sea, and before it lies a
    /// basin `basin` metres wide. Lay it after everything else near it.
    pub(super) fn waterfront(
        &mut self,
        edge: &[[f32; 2]],
        behind: f32,
        over: f32,
        basin: f32,
    ) -> Seat {
        let ground = beside(edge, behind * 0.5 - 2.0);
        self.pad(&ground, behind + 6.0, 48.0, over, 0.7);
        let water = beside(edge, -basin * 0.5);
        self.pad(&water, basin, FALL, -BASIN, 0.0);
        let mid = edge.len() / 2;
        let (a, b) = (edge[0], edge[edge.len() - 1]);
        let across = unit([b[0] - a[0], b[1] - a[1]]);
        let ahead = [across[1], -across[0]];
        // Over its middle: the chord's, not the arc's.
        let half = 0.5 * super::apart(a, b);
        let at = [
            edge[mid][0] + ahead[0] * behind * 0.5,
            edge[mid][1] + ahead[1] * behind * 0.5,
        ];
        self.shore = Some(Shore {
            edge: edge.iter().map(|&p| self.frame.out(p)).collect(),
            over,
            behind,
            mole: None,
        });
        Seat {
            frame: self.frame.sub(at, ahead),
            half: [half, behind * 0.5],
        }
    }

    /// A mole along `line`, from the edge of the waterfront just laid out
    /// into the water, `over` the sea as the quay is.
    pub(super) fn mole(
        &mut self,
        line: &[[f32; 2]],
        half: f32,
        room: f32,
        over: f32,
        made_for: MoleFor,
    ) {
        let line = &curved(line, 6.0);
        let head = line[line.len() - 1];
        // Water round all of it, as deep as before the quay, where the basin
        // does not reach: and none of it over the quay.
        let off = |p: &[f32; 2]| super::apart(*p, line[0]);
        let out: Vec<[f32; 2]> = line
            .iter()
            .copied()
            .filter(|p| off(p) > half + 23.0)
            .collect();
        if out.len() > 1 {
            self.pad(&out, 2.0 * half + 30.0, 7.0, -BASIN, 0.0);
        }
        if off(&head) > room + 23.0 {
            self.pad(&[head], 2.0 * room + 30.0, 7.0, -BASIN, 0.0);
        }
        self.pad(line, 2.0 * half, FALL, over, 0.0);
        self.pad(&[head], 2.0 * room, FALL, over, 0.0);
        let line = line.iter().map(|&p| self.frame.out(p)).collect::<Vec<_>>();
        if let Some(shore) = &mut self.shore {
            shore.mole = Some(Mole {
                line,
                half,
                room,
                made_for,
            });
        }
    }

    /// Ground for a handful of houses at `at`, `over` the sea, looking along
    /// `ahead`.
    pub(super) fn hamlet(&mut self, at: [f32; 2], ahead: [f32; 2], room: f32, over: f32) {
        self.pad(&[at], 2.0 * room, 22.0, over, 0.6);
        let frame = self.frame.sub(at, ahead);
        self.hamlets.push(Hamlet { frame, room });
    }

    /// Rocks out of the sea at `at`, `up` metres over a floor that lies
    /// `deep` under it.
    pub(super) fn stack(&mut self, at: [f32; 2], deep: f32, up: f32) {
        let (wide, sides) = (self.roll.between(3.0, 9.0), self.roll.between(0.55, 0.9));
        self.hill(&[at], wide, 8.0 + (deep + up) * sides, deep + up);
    }
}
