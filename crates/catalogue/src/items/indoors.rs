//! Houses one walks into (#2174): what every kit's own has in common. A wall
//! with its openings cut out of it, a door that opens for who comes, the
//! pane of an open window, and plain joiner's furniture that somebody can sit
//! on. What a house is finished in, how its frame, its roof and its lamps
//! look, stays with its kit.
//!
//! A room wants a solid roof and solid walls: the camera comes inside by
//! them, rain stays out, and the daylight in it is what its openings let in
//! (the game feels for it, no part says so). Its panes are cards with real
//! holes, never solid, and nothing that moves is solid either, so a door
//! shuts nobody out.

use std::f32::consts::FRAC_PI_2;

use super::util::{
    drum, face_uv_offset, firm, id_quat, nest, plane, plus, prim, quat_x, seat, slab, turning,
    with_face,
};
use crate::making::bind_tight;
use crate::pds::generator::FaceKey;
use crate::pds::life::InhabitantsParams;
use crate::pds::{
    Fp, Generator, GeneratorKind, Slide, SlideTerm, SovereignMaterialSettings, SpinTerm,
};
use crate::seeded::ThemeArchetype;

/// How far a door turns to stand open (degrees), and from how near somebody
/// opens it (m).
const OPEN_DEG: f32 = 98.0;
const NEAR_M: f32 = 2.3;

/// How far its floor is to lie over the highest ground under a house (m):
/// what an entry's `walk_in` leaves of the floor's height.
pub(in crate::items) const OVER: f32 = 0.06;

/// The steps of a [`stoop`]: how many, how high and how deep each is.
const STEPS: usize = 3;
const RISE: f32 = 0.24;
const TREAD: f32 = 0.32;

/// A hole in a [`Wall`]: its middle along the wall, its width, and its foot
/// and head over the wall's own foot.
#[derive(Clone, Copy, Debug)]
pub(in crate::items) struct Opening {
    pub x: f32,
    pub wide: f32,
    pub sill: f32,
    pub head: f32,
}

impl Opening {
    pub const fn door(x: f32, wide: f32, head: f32) -> Self {
        Self {
            x,
            wide,
            sill: 0.0,
            head,
        }
    }

    pub const fn window(x: f32, wide: f32, [sill, head]: [f32; 2]) -> Self {
        Self {
            x,
            wide,
            sill,
            head,
        }
    }

    /// Its middle on the wall's face, and its size.
    pub fn middle(&self) -> [f32; 3] {
        [self.x, (self.sill + self.head) / 2.0, 0.0]
    }

    pub fn size(&self) -> [f32; 2] {
        [self.wide, self.head - self.sill]
    }
}

/// A solid wall on the origin that runs along X, its face at Z = 0 looking
/// at -Z and its back in the room, with `openings` cut out of it from left to
/// right.
pub(in crate::items) struct Wall<'a> {
    pub wide: f32,
    pub tall: f32,
    pub thick: f32,
    pub openings: &'a [Opening],
}

impl Wall<'_> {
    /// The stones of it, `outside` on the face and `inside` on the back, each
    /// coat running on from one stone to the next. One and the same on both
    /// runs on over the face, which nobody tells of a plaster.
    pub fn of(
        &self,
        outside: impl Into<SovereignMaterialSettings>,
        inside: impl Into<SovereignMaterialSettings>,
    ) -> Vec<Generator> {
        let (outside, inside) = (outside.into(), inside.into());
        let mut parts = Vec::new();
        let mut stone = |[x0, x1]: [f32; 2], [y0, y1]: [f32; 2]| {
            if x1 - x0 < 0.02 || y1 - y0 < 0.02 {
                return;
            }
            let at = [(x0 + x1) / 2.0, (y0 + y1) / 2.0, self.thick / 2.0];
            let coat = |coat: &SovereignMaterialSettings, face| {
                let mut coat = coat.clone();
                coat.uv_offset = face_uv_offset(face, at);
                coat
            };
            let mut part = slab(
                [x1 - x0, y1 - y0, self.thick],
                at,
                coat(&outside, FaceKey::SideNz),
            );
            if inside != outside {
                part.kind = with_face(part.kind, FaceKey::SidePz, coat(&inside, FaceKey::SidePz));
            }
            parts.push(firm(part));
        };
        let mut from = -self.wide / 2.0;
        for hole in self.openings {
            let [left, right] = [hole.x - hole.wide / 2.0, hole.x + hole.wide / 2.0];
            stone([from, left], [0.0, self.tall]);
            stone([left, right], [0.0, hole.sill]);
            stone([left, right], [hole.head, self.tall]);
            from = right;
        }
        stone([from, self.wide / 2.0], [0.0, self.tall]);
        parts
    }
}

/// Steps down from a house's `floor` to ground that falls away before its
/// door, `wide` metres of them: the edge they lean on is the origin, and they
/// lead out to -Z. A house stands on the highest ground under it, so on
/// level ground they lie in the earth, and on a slope as many of them come
/// out of it as it takes.
pub(in crate::items) fn stoop(
    floor: f32,
    wide: f32,
    coat: impl Into<SovereignMaterialSettings>,
) -> Vec<Generator> {
    let coat = coat.into();
    (1..=STEPS)
        .map(|k| {
            let n = k as f32;
            let [top, foot] = [
                floor - RISE * n,
                floor - RISE * (STEPS as f32 + 1.0) - 0.02 * n,
            ];
            // No two end in one place, not even inside what they lean on.
            let back = 0.02 * (n + 1.0);
            let deep = TREAD * n + back;
            firm(slab(
                [wide + 0.16 * n, top - foot, deep],
                [0.0, (top + foot) / 2.0, back - deep / 2.0],
                coat.clone(),
            ))
        })
        .collect()
}

/// The pane of an open window, its middle at `at`, `size` wide and high: a
/// card whose glass is cut out, seen from both sides.
pub(in crate::items) fn pane(
    at: [f32; 3],
    size: [f32; 2],
    card: impl Into<SovereignMaterialSettings>,
) -> Generator {
    prim(plane(size, card.into()), at, quat_x(-FRAC_PI_2))
}

/// Which way a door goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::items) enum Swing {
    /// Into the room, which lies toward +Z, or out of it.
    Inward,
    Outward,
}

/// A door that opens for who comes, drawn shut: `leaf`, its boards, straps
/// and handle, hung on a pin `tall` high that stands on `hinge`. It runs
/// from there toward `along`, a sign on X. What is plain of it is bound.
pub(in crate::items) fn hung(
    hinge: [f32; 3],
    tall: f32,
    along: f32,
    swing: Swing,
    pin: impl Into<SovereignMaterialSettings>,
    leaf: Vec<Generator>,
) -> Generator {
    // A turn about +Y takes +X toward -Z.
    let out = if swing == Swing::Outward { 1.0 } else { -1.0 };
    turning(
        drum(0.022, tall, 6, plus(hinge, [0.0, tall / 2.0, 0.0]), pin),
        [0.0, 1.0, 0.0],
        SpinTerm::Opens {
            turn: Fp(out * along.signum() * OPEN_DEG),
            near: Fp(NEAR_M),
        },
        bind_tight(leaf),
    )
}

/// A door that slides `by` metres along X out of the way of who comes:
/// `panel` with the rest of its leaf on it, drawn shut.
pub(in crate::items) fn slid(panel: Generator, by: f32, leaf: Vec<Generator>) -> Generator {
    let mut panel = nest(panel, leaf);
    panel.slide = Some(Slide::along(
        [1.0, 0.0, 0.0],
        SlideTerm::Opens {
            by: Fp(by),
            near: Fp(NEAR_M),
        },
    ));
    panel
}

/// `parts` with their lamps and fires lit by day as well: a room is dim at
/// noon, and the street's rule, that a lamp is lost beside the sun, is not
/// its own.
pub(in crate::items) fn burning(mut parts: Vec<Generator>) -> Vec<Generator> {
    for part in &mut parts {
        if let Some(light) = &mut part.light {
            light.dusk_to_dawn = false;
        }
        part.children = burning(std::mem::take(&mut part.children));
    }
    parts
}

/// Somebody of the kit's own people who keeps the house: they go no further
/// from `at` than `roam`.
pub(in crate::items) fn keeper(
    at: [f32; 3],
    roam: f32,
    theme: ThemeArchetype,
    seed: u64,
) -> Generator {
    let mut who = InhabitantsParams::of(crate::pds::life::PEOPLE, 1, seed);
    who.roam = Fp(roam);
    who.dress = theme.label().to_owned();
    prim(GeneratorKind::Inhabitants(who), at, id_quat())
}

/// A joiner's furniture: what its boards, its legs and its cushions are of.
/// Every piece stands on the origin and looks at -Z.
pub(in crate::items) struct Joinery {
    pub board: SovereignMaterialSettings,
    pub leg: SovereignMaterialSettings,
    pub pad: Option<SovereignMaterialSettings>,
}

impl Joinery {
    fn board(&self, size: [f32; 3], at: [f32; 3]) -> Generator {
        slab(size, at, self.board.clone())
    }

    fn leg(&self, size: [f32; 3], at: [f32; 3]) -> Generator {
        slab(size, at, self.leg.clone())
    }

    /// Four legs to just under `high` at the corners of `wide` by `deep`.
    fn legs(&self, [wide, high, deep]: [f32; 3], thick: f32) -> Vec<Generator> {
        let mut parts = Vec::new();
        for e in [-1.0, 1.0] {
            for f in [-1.0, 1.0] {
                let at = [
                    e * (wide - thick) / 2.0,
                    high / 2.0,
                    f * (deep - thick) / 2.0,
                ];
                parts.push(self.leg([thick, high, thick], at));
            }
        }
        parts
    }

    /// A table `wide`, `high` and `deep`.
    pub fn table(&self, [wide, high, deep]: [f32; 3]) -> Vec<Generator> {
        let mut parts = self.legs([wide - 0.12, high - 0.045, deep - 0.12], 0.07);
        parts.push(firm(
            self.board([wide, 0.05, deep], [0.0, high - 0.025, 0.0]),
        ));
        parts.push(self.leg([wide - 0.2, 0.08, deep - 0.16], [0.0, high - 0.085, 0.0]));
        parts
    }

    /// A bench `wide` with room for `places` side by side, no back to it.
    pub fn bench(&self, wide: f32, places: u32) -> Vec<Generator> {
        const HIGH: f32 = 0.46;
        let mut parts = vec![firm(
            self.board([wide, 0.055, 0.34], [0.0, HIGH - 0.0275, 0.0]),
        )];
        for e in [-1.0, 1.0] {
            parts.push(self.leg(
                [0.06, HIGH - 0.05, 0.28],
                [e * (wide / 2.0 - 0.22), (HIGH - 0.05) / 2.0, 0.0],
            ));
        }
        parts.push(self.leg([wide - 0.42, 0.07, 0.04], [0.0, 0.20, 0.0]));
        parts.push(seat([0.0, HIGH, 0.0], places));
        parts
    }

    /// A chair with a back of rails.
    pub fn chair(&self) -> Vec<Generator> {
        const HIGH: f32 = 0.45;
        const BACK: f32 = 0.92;
        let mut parts = self.legs([0.40, HIGH - 0.03, 0.40], 0.042);
        parts.push(firm(
            self.board([0.44, 0.04, 0.43], [0.0, HIGH - 0.02, 0.0]),
        ));
        let mut top = HIGH;
        if let Some(pad) = &self.pad {
            parts.push(slab(
                [0.39, 0.05, 0.38],
                [0.0, HIGH + 0.02, -0.01],
                pad.clone(),
            ));
            top += 0.045;
        }
        for e in [-1.0, 1.0] {
            parts.push(self.leg(
                [0.042, BACK - HIGH, 0.040],
                [e * 0.179, (BACK + HIGH) / 2.0, 0.180],
            ));
        }
        for y in [0.66, 0.86] {
            parts.push(self.board([0.33, 0.10, 0.025], [0.0, y, 0.182]));
        }
        parts.push(seat([0.0, top, 0.0], 1));
        parts
    }

    /// A settle: a bench with a high back and ends, `wide`.
    pub fn settle(&self, wide: f32, places: u32) -> Vec<Generator> {
        const HIGH: f32 = 0.45;
        let mut parts = vec![
            firm(self.board([wide, HIGH - 0.02, 0.46], [0.0, (HIGH - 0.02) / 2.0, 0.02])),
            firm(self.board([wide - 0.02, 1.32, 0.05], [0.0, 0.66, 0.27])),
            self.leg([wide + 0.10, 0.07, 0.11], [0.0, 1.35, 0.26]),
        ];
        for e in [-1.0, 1.0] {
            parts.push(firm(
                self.leg([0.06, 0.70, 0.52], [e * (wide / 2.0 + 0.02), 0.35, 0.02]),
            ));
        }
        let mut top = HIGH - 0.02;
        if let Some(pad) = &self.pad {
            parts.push(slab(
                [wide - 0.05, 0.07, 0.42],
                [0.0, HIGH + 0.01, -0.005],
                pad.clone(),
            ));
            top = HIGH + 0.045;
        }
        parts.push(seat([0.0, top, -0.02], places));
        parts
    }

    /// Open shelves against a wall, `wide`, `high` and `deep`, with `boards`
    /// of them; gives how high each one's top is as well.
    pub fn shelves(
        &self,
        [wide, high, deep]: [f32; 3],
        boards: usize,
    ) -> (Vec<Generator>, Vec<f32>) {
        let mut parts = Vec::new();
        for e in [-1.0, 1.0] {
            parts.push(firm(self.leg(
                [0.05, high, deep],
                [e * (wide / 2.0 - 0.025), high / 2.0, 0.0],
            )));
        }
        let tops: Vec<f32> = (0..boards)
            .map(|i| 0.12 + (high - 0.16) * i as f32 / (boards - 1).max(1) as f32)
            .collect();
        for &y in &tops {
            parts.push(self.board([wide - 0.10, 0.035, deep - 0.02], [0.0, y - 0.0175, 0.0]));
        }
        (parts, tops)
    }

    /// A bar: a closed front of boards under a top that stands out, `wide`,
    /// `high` and `deep`. Whoever serves stands toward +Z.
    pub fn counter(&self, [wide, high, deep]: [f32; 3]) -> Vec<Generator> {
        vec![
            firm(self.board(
                [wide, high - 0.05, deep - 0.14],
                [0.0, (high - 0.05) / 2.0, 0.03],
            )),
            firm(self.leg([wide + 0.14, 0.06, deep], [0.0, high - 0.03, 0.0])),
            self.leg([wide + 0.04, 0.12, deep - 0.08], [0.0, 0.06, 0.03]),
        ]
    }
}

/// The places of `n` along X, `apart` from one another, round the middle.
pub(in crate::items) fn row(n: usize, apart: f32) -> impl Iterator<Item = f32> {
    (0..n).map(move |i| (i as f32 - (n - 1) as f32 / 2.0) * apart)
}

/// Beams along Z under a ceiling whose underside is at `top`, `xs` where they
/// lie, from `z[0]` to `z[1]`, each `size` wide and deep.
pub(in crate::items) fn joists(
    xs: impl IntoIterator<Item = f32>,
    top: f32,
    z: [f32; 2],
    [wide, deep]: [f32; 2],
    coat: impl Into<SovereignMaterialSettings>,
) -> Vec<Generator> {
    let coat = coat.into();
    xs.into_iter()
        .map(|x| {
            slab(
                [wide, deep, z[1] - z[0]],
                [x, top - deep / 2.0 + 0.01, (z[0] + z[1]) / 2.0],
                coat.clone(),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::ENTRIES;
    use super::super::util::placed;
    use super::*;
    use bevy::math::Vec3Swizzles;

    /// What a house one walks into has (#2174): a door that opens, a lamp, a
    /// seat, and somebody who keeps it, who does not hold the door open from
    /// where they belong.
    #[test]
    fn a_house_one_walks_into_is_one() {
        let mut houses = 0;
        for entry in ENTRIES.iter().filter(|entry| entry.walk_in().is_some()) {
            houses += 1;
            let slug = entry.slug();
            let tree = entry.build("did:plc:indoors");
            let parts = placed(&tree);
            let doors: Vec<_> = parts
                .iter()
                .filter_map(|part| {
                    let turns = part.node.spin.as_ref().and_then(|spin| {
                        spin.terms.iter().find_map(|term| match term {
                            SpinTerm::Opens { near, .. } => Some(near.0),
                            _ => None,
                        })
                    });
                    let slides = part.node.slide.as_ref().and_then(|slide| {
                        slide.terms.iter().find_map(|term| match term {
                            SlideTerm::Opens { near, .. } => Some(near.0),
                            _ => None,
                        })
                    });
                    Some((part.world.translation.xz(), turns.or(slides)?))
                })
                .collect();
            let of = |is: fn(&GeneratorKind) -> bool| {
                parts
                    .iter()
                    .filter(move |part| is(&part.node.kind))
                    .collect::<Vec<_>>()
            };
            let keepers = of(|kind| matches!(kind, GeneratorKind::Inhabitants(_)));
            let seats = of(|kind| matches!(kind, GeneratorKind::Seat(_)));
            assert!(!doors.is_empty(), "{slug}: no door");
            assert!(!keepers.is_empty(), "{slug}: nobody keeps it");
            assert!(!seats.is_empty(), "{slug}: nowhere to sit");
            assert!(
                parts.iter().any(|part| part.node.light.is_some()),
                "{slug}: dark"
            );
            for keeper in keepers {
                let home = keeper.world.translation.xz();
                for &(door, near) in &doors {
                    let off = home.distance(door);
                    assert!(
                        off >= near + 0.5,
                        "{slug}: whoever keeps it stands {off:.2} m from its door"
                    );
                }
            }
        }
        assert!(houses >= 5, "{houses}");
    }
}
