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
    bind_walls, drum, face_uv_offset, firm, id_quat, limb, nest, plane, plus, prim, quat_x, seat,
    slab, turned, turning, with_face,
};
use crate::making::bind_tight;
use crate::pds::generator::FaceKey;
use crate::pds::life::InhabitantsParams;
use crate::pds::{
    Fp, Fp2, Generator, GeneratorKind, Slide, SlideTerm, SovereignMaterialSettings,
    SovereignTextureConfig, SpinTerm,
};
use crate::seeded::ThemeArchetype;

/// How far a door turns to stand open (degrees), and from how near somebody
/// opens it (m).
const OPEN_DEG: f32 = 98.0;
const NEAR_M: f32 = 2.3;

/// How far its floor is to lie over the highest ground under a house (m):
/// what an entry's `walk_in` leaves of the floor's height.
pub(in crate::items) const OVER: f32 = 0.06;

/// The steps of a [`stoop`]: how many, how high and how deep each is. A house
/// is drawn up to 1.76 times its size (a landmark on its perch), so one that
/// may lead a place has [`LOW_RISE`] steps: nobody walks up more than 0.4 m.
const STEPS: usize = 3;
const RISE: f32 = 0.24;
const TREAD: f32 = 0.32;
const LOW_STEPS: usize = 4;
const LOW_RISE: f32 = 0.17;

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

    /// The same wall as two skins, one for either coat: each stone is a plain
    /// block then, and [`housed`] writes a house's blocks down together, at a
    /// fifth of the bytes. A coat starts anew with each stone, so it is for a
    /// wall whose pattern does not tell: boards, rubble, plaster.
    pub fn lined(
        &self,
        outside: impl Into<SovereignMaterialSettings>,
        inside: impl Into<SovereignMaterialSettings>,
    ) -> Vec<Generator> {
        // The inner skin keeps a hair back from the outer one's edges, so
        // that no two faces lie in one plane where the skins lap.
        const LAP: f32 = 0.02;
        const HAIR: f32 = 0.006;
        let half = self.thick / 2.0;
        let skin = |wide: f32, tall: f32, thick: f32, openings: &[Opening], coat| {
            Wall {
                wide,
                tall,
                thick,
                openings,
            }
            .of_one(coat)
        };
        let mut parts = skin(
            self.wide,
            self.tall,
            half + LAP,
            self.openings,
            outside.into(),
        );
        let holes: Vec<Opening> = (self.openings.iter())
            .map(|hole| Opening {
                x: hole.x,
                wide: hole.wide + 2.0 * HAIR,
                sill: (hole.sill - HAIR).max(0.0),
                head: hole.head + HAIR,
            })
            .collect();
        let inner = skin(
            self.wide - 2.0 * HAIR,
            self.tall - HAIR,
            half,
            &holes,
            inside.into(),
        );
        parts.extend(inner.into_iter().map(|mut stone| {
            stone.transform.translation.0[2] += half;
            stone
        }));
        parts
    }

    /// The stones in one coat, each as plain as a block can be.
    fn of_one(&self, coat: SovereignMaterialSettings) -> Vec<Generator> {
        let mut parts = self.of(coat.clone(), coat.clone());
        for part in &mut parts {
            if let Some(common) = part.kind.common_mut() {
                common.material.uv_offset = coat.uv_offset;
            }
        }
        parts
    }
}

/// A house of `parts` on its `ground` and its `footing`, in as few bytes as
/// it goes: what is solid of it, blocks and drums, is written down together,
/// and so is what is plain. Only a solid block is written so with its texture,
/// so a board that has one is made solid: it lies on a wall, a beam or the
/// floor.
pub(in crate::items) fn housed(
    ground: Generator,
    footing: Generator,
    mut parts: Vec<Generator>,
) -> Generator {
    for part in &mut parts {
        if let GeneratorKind::Cuboid { common, .. } = &mut part.kind {
            common.solid |= common.material.texture != SovereignTextureConfig::None;
        }
    }
    let (solid, mut rest): (Vec<_>, Vec<_>) = parts
        .into_iter()
        .partition(|part| part.kind.common().is_some_and(|common| common.solid));
    rest.extend(bind_walls(solid));
    // The footing stays a part of its own: how deep a house is founded is
    // read off it.
    let mut whole = vec![footing];
    whole.extend(bind_tight(rest));
    nest(ground, whole)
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
    flight([STEPS as f32, RISE], floor, wide, coat.into())
}

/// A [`stoop`] of a house that may lead a place, and is drawn larger there.
pub(in crate::items) fn low_stoop(
    floor: f32,
    wide: f32,
    coat: impl Into<SovereignMaterialSettings>,
) -> Vec<Generator> {
    flight([LOW_STEPS as f32, LOW_RISE], floor, wide, coat.into())
}

fn flight(
    [steps, rise]: [f32; 2],
    floor: f32,
    wide: f32,
    coat: SovereignMaterialSettings,
) -> Vec<Generator> {
    (1..=steps as usize)
        .map(|k| {
            let n = k as f32;
            let [top, foot] = [floor - rise * n, floor - rise * (steps + 1.0) - 0.02 * n];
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

/// How thick the coat on the inside of a wall is, as a board of its own.
const LINING: f32 = 0.02;

/// `parts` with what is solid and plain in them - walls, posts, benches - as
/// a few drawings, for a tenth of the bytes: every box of its own names its
/// whole coat, and a house has a hundred of them. A wall that wears another
/// coat within becomes two boards, the wall and its lining, and a coat begins
/// anew on each stone.
///
/// For the end, before `bind_tight`, which finishes the rest. What stands in
/// the ground, the footing, stays a part of its own: that is where one looks
/// for what the house is founded on.
pub(in crate::items) fn massed(parts: Vec<Generator>) -> Vec<Generator> {
    let (mut walls, mut rest) = (Vec::new(), Vec::new());
    for mut part in parts {
        let still = part.children.is_empty()
            && part.light.is_none()
            && part.spin.is_none()
            && part.slide.is_none();
        let y = part.transform.translation.0[1];
        let binds = match &part.kind {
            GeneratorKind::Cuboid { size, common } => common.solid && y - size.0[1] / 2.0 > -0.5,
            GeneratorKind::Cylinder { height, common, .. } => {
                common.solid && y - height.0 / 2.0 > -0.5
            }
            _ => false,
        };
        if !(binds && still) {
            rest.push(part);
            continue;
        }
        if let GeneratorKind::Cuboid { size, common } = &mut part.kind {
            common.material.uv_offset = Fp2([0.0; 2]);
            let lined = matches!(&common.faces[..], [one] if one.face == FaceKey::SidePz);
            if lined {
                let mut lining = common.faces.remove(0).material;
                lining.uv_offset = Fp2([0.0; 2]);
                let [wide, tall, thick] = size.0;
                size.0[2] = thick - LINING;
                let turn = part.transform.rotation;
                let middle = part.transform.translation.0;
                let moved = |z: f32| plus(middle, turned(turn, [0.0, 0.0, z]));
                let at = moved((thick - LINING) / 2.0);
                let mut board = firm(slab([wide, tall, LINING], at, lining));
                board.transform.rotation = turn;
                walls.push(board);
                part.transform.translation.0 = moved(-LINING / 2.0);
            }
        }
        walls.push(part);
    }
    rest.extend(bind_walls(walls));
    rest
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

/// A cask, a jar or a jug of straight rings on `foot`, its `outline` by radius
/// and height from the foot up: what [`housed`] writes down in a few bytes
/// each, where a part thrown in one piece takes half a kilobyte. In one plain
/// coat, and never solid.
pub(in crate::items) fn ringed(
    outline: &[(f32, f32)],
    sides: u32,
    foot: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Vec<Generator> {
    let coat = coat.into();
    outline
        .windows(2)
        .map(|ring| {
            let on = |(r, y): (f32, f32)| [foot[0], foot[1] + y, foot[2], r];
            limb(&[on(ring[0]), on(ring[1])], [sides, 2], coat.clone())
        })
        .collect()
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
