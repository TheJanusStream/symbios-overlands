//! What a place builds and moors at the water (#2117): lengths of quay wall,
//! piers, goods, a crane, a light, boats - each kind one set, drawn once in
//! the manner of the theme (`catalogue::items::crafts::waterside`).

use std::collections::BTreeMap;

use super::style::Front;
use super::{Frame, Lot, Site, Town, Use, apart};
use crate::catalogue::waterside as kit;
pub use crate::catalogue::waterside::{Boat, Piece};
use crate::pds::instances::{COPY_SCALE_ONE, centimetres, tenths_of_degree};
use crate::pds::{
    Generator, InstanceCopy, InstanceSolid, InstanceVariant, Placement, TransformData,
};
use crate::seeded::ThemeArchetype;
use crate::seeded::names::{QUAY, WATERSIDE};

/// What the set of `piece` is named by in a record.
fn name(piece: Piece) -> String {
    let word = match piece {
        Piece::Quay => return QUAY.to_string(),
        Piece::Pier(k) => format!("pier_{k}"),
        Piece::Bollard => "bollard".to_string(),
        Piece::Lamp => "lamp".to_string(),
        Piece::Goods(k) => format!("goods_{k}"),
        Piece::Crane => "crane".to_string(),
        Piece::Beacon => "beacon".to_string(),
        Piece::Boat {
            size,
            colour,
            under_sail,
        } => {
            let size = match size {
                Boat::Small => "small",
                Boat::Middle => "middle",
                Boat::Large => "large",
            };
            let sails = if under_sail { "_sails" } else { "" };
            format!("boat_{size}_{colour}{sails}")
        }
    };
    format!("{WATERSIDE}{word}")
}

/// A deck and a wall are the boxes they are drawn as, to the hand; what has a
/// shape of its own is met as it is shaped.
fn solid(piece: Piece) -> InstanceSolid {
    match piece {
        Piece::Crane | Piece::Beacon | Piece::Boat { .. } => InstanceSolid::Shell,
        _ => InstanceSolid::Box,
    }
}

/// How high one stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum High {
    /// On the ground under its middle.
    Ground,
    /// This far over the sea (m).
    Sea(f32),
}

/// One thing at the water, where it stands.
#[derive(Clone, Copy, Debug)]
pub struct Work {
    pub piece: Piece,
    pub frame: Frame,
    pub high: High,
}

/// How far round a work the harbour is kept clear of what else stands in the
/// sea (m).
const BERTH: f32 = 17.0;

impl Town {
    /// The water its boats and piers take, as discs.
    pub fn harbour(&self) -> impl Iterator<Item = ([f32; 2], f32)> {
        let sea = |work: &&Work| matches!(work.piece, Piece::Boat { .. } | Piece::Pier(_));
        let works = self.works.iter().filter(sea);
        works.map(|work| (work.frame.at, BERTH))
    }

    /// Its waterside as sets: each one's name, what it draws, and where its
    /// copies stand, over a sea at `water`.
    pub fn waterside(
        &self,
        theme: ThemeArchetype,
        water: f32,
    ) -> Vec<(String, Generator, Placement)> {
        // What snaps to the ground and what does not are sets apart.
        let mut sets: BTreeMap<(Piece, bool), Vec<InstanceCopy>> = BTreeMap::new();
        for work in &self.works {
            let (snap, y) = match work.high {
                High::Ground => (true, 0.0),
                High::Sea(over) => (false, water + over),
            };
            let copies = sets.entry((work.piece, snap)).or_default();
            // Neighbours in a wall lap: a finger apart in height, their tops
            // do not flicker.
            let step = if work.piece == Piece::Quay && copies.len() % 2 == 1 {
                -0.012
            } else {
                0.0
            };
            copies.push(InstanceCopy {
                x_cm: centimetres(work.frame.at[0]),
                z_cm: centimetres(work.frame.at[1]),
                yaw_ddeg: tenths_of_degree(-work.frame.yaw().to_degrees()),
                variant: 0,
                scale_pm: COPY_SCALE_ONE,
                y_cm: centimetres(y + step),
            });
        }
        sets.into_iter()
            .map(|((piece, snap), copies)| {
                let name = name(piece);
                let placement = Placement::Instances {
                    generator_ref: name.clone(),
                    transform: TransformData::default(),
                    snap_to_terrain: snap,
                    solid: solid(piece),
                    variants: vec![InstanceVariant {
                        seed: None,
                        params: Default::default(),
                    }],
                    copies,
                    line: None,
                };
                (name, kit::piece(theme, piece), placement)
            })
            .collect()
    }
}

impl Site<'_> {
    /// A handful of houses on each of the land's hamlets, round a middle of
    /// their own.
    pub(super) fn hamlets(&mut self) {
        for hamlet in self.land.hamlets.clone() {
            let homes = self.roll.count(2, 3) + (3.0 * self.sliders.settled) as usize;
            let from = self.roll.between(0.0, std::f32::consts::TAU);
            for k in 0..homes {
                let house = self.style.house(Front::Edge, self.sliders, &mut self.roll);
                let turn = from
                    + (k as f32 + self.roll.near(0.0, 0.14)) / homes as f32 * std::f32::consts::TAU;
                let half = [house.fit.frontage_m() * 0.5, house.fit.depth_m() * 0.5];
                let off = hamlet.room - half[1] - 1.0;
                let out = [libm::sinf(turn), libm::cosf(turn)];
                let at = [out[0] * off, out[1] * off];
                let lot = Lot {
                    frame: hamlet.frame.sub(at, [-out[0], -out[1]]),
                    half,
                };
                if off > half[1] + 1.0 && self.free(&lot) {
                    self.take(lot, 1.2);
                    self.plots.push(super::Plot {
                        lot,
                        kind: house.kind,
                        fit: house.fit,
                    });
                }
            }
            self.thing_at(hamlet.frame, 1.6, Use::Market);
            for _ in 0..5 {
                let (turn, size) = (
                    self.roll.between(0.0, std::f32::consts::TAU),
                    self.roll.between(0.6, 0.95),
                );
                let off = hamlet.room * self.roll.between(0.7, 1.05);
                let at = [libm::sinf(turn) * off, libm::cosf(turn) * off];
                self.tree(hamlet.frame.out(at), size);
            }
        }
    }

    /// Whether anything of the works stands nearer to `p` than `clear` (m).
    pub(super) fn works_near(&self, p: [f32; 2], clear: f32) -> bool {
        self.works
            .iter()
            .any(|work| apart(work.frame.at, p) < clear)
    }
}
