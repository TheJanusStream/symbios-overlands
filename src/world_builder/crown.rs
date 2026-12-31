//! A crown lit as one body (#2153).
//!
//! A leaf card is a flat plate, and lit as one it is bright or dark all over:
//! a crown of them is a heap of light and dark splinters. What the eye knows
//! is a body of leaves, bright toward the sun and darker away from it, each
//! bough's clump a body of its own. So a card's normals are bent out of the
//! leaves round it.
//!
//! Out of them is down the slope of their density: every card is weighed into
//! a coarse grid over the crown, the grid is blurred, and where a corner
//! stands on the slope of a clump its normal turns down it. In the middle of
//! a clump, on a leaf by itself and along a flat frond there is next to no
//! slope, and the card keeps the light of its own face.
//!
//! The shader turns a card's normal over where it is seen from behind
//! (`StandardMaterial::double_sided`). A card is therefore wound so that its
//! front looks out of the crown: from outside, where a tree is looked at
//! from, the bent normal is taken as it is.
//!
//! For the eye alone: nothing of it is in a record, and no two clients have
//! to agree on it.

use bevy::mesh::{Indices, VertexAttributeValues};
use bevy::prelude::*;

/// How many cards a plant has at the least for its leaves to be a body.
const LEAST_CARDS: usize = 16;

/// How many cells the grid has along the longest side of the crown.
const CELLS: f32 = 14.0;

/// Empty cells round the crown, for the blur to run out in.
const MARGIN: f32 = 3.0;

/// How often the grid is blurred.
const BLURS: usize = 2;

/// How far a corner on the steepest slope turns from its card's own normal to
/// the way out of the crown (0 not at all, 1 all the way).
const BENT: f32 = 0.85;

/// How steep that slope is: the share of the density lost over a cell.
const STEEP: f32 = 0.35;

/// How far against the way out a card has to look before it is wound the
/// other way: less than this is the rounding of a slope that is none.
const LOOKS_IN: f32 = 1e-3;

/// How much of straight up is mixed into the way out: the sky lights a crown
/// from above, and its underside is not as dark as a ball's.
const SKYWARD: f32 = 0.4;

/// How dense the leaves of a plant stand, for its cards to be lit by.
pub(super) struct Crown {
    /// The corner of the grid.
    from: Vec3,
    /// The side of a cell.
    cell: f32,
    size: UVec3,
    density: Vec<f32>,
}

impl Crown {
    /// The crown of `cards`, each as its middle and its area; `None` for a
    /// plant of a few leaves, whose cards are lit as they are.
    pub(super) fn of(cards: &[(Vec3, f32)]) -> Option<Self> {
        let sound = |(at, area): &&(Vec3, f32)| at.is_finite() && area.is_finite() && *area > 0.0;
        let mut count = 0;
        let (mut low, mut high) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        for (at, _) in cards.iter().filter(sound) {
            count += 1;
            low = low.min(*at);
            high = high.max(*at);
        }
        if count < LEAST_CARDS {
            return None;
        }
        let cell = (high - low).max_element() / CELLS;
        if !(cell.is_finite() && cell > 1e-4) {
            return None;
        }
        let size = ((high - low) / cell + 2.0 * MARGIN + 2.0).as_uvec3();
        let mut crown = Self {
            from: low - MARGIN * cell,
            cell,
            size,
            density: vec![0.0; (size.x * size.y * size.z) as usize],
        };
        for (at, area) in cards.iter().filter(sound) {
            for (node, share) in crown.nodes(*at) {
                crown.density[node] += area * share;
            }
        }
        for _ in 0..BLURS {
            crown.blur();
        }
        Some(crown)
    }

    /// The eight nodes round `at` and the share each has of it.
    fn nodes(&self, at: Vec3) -> [(usize, f32); 8] {
        let most = (self.size - 2).as_vec3();
        let place = ((at - self.from) / self.cell).clamp(Vec3::ZERO, most);
        let low = place.floor();
        let part = place - low;
        let low = low.as_uvec3();
        std::array::from_fn(|corner| {
            let step = UVec3::new(
                corner as u32 & 1,
                corner as u32 >> 1 & 1,
                corner as u32 >> 2,
            );
            let share = Vec3::select(step.cmpeq(UVec3::ONE), part, 1.0 - part);
            (self.index(low + step), share.element_product())
        })
    }

    fn index(&self, node: UVec3) -> usize {
        ((node.z * self.size.y + node.y) * self.size.x + node.x) as usize
    }

    /// Each node takes a quarter of either neighbour, axis by axis.
    fn blur(&mut self) {
        for (length, stride) in [
            (self.size.x, 1),
            (self.size.y, self.size.x),
            (self.size.z, self.size.x * self.size.y),
        ] {
            let (length, stride) = (length as usize, stride as usize);
            for start in 0..self.density.len() {
                if start / stride % length != 0 {
                    continue;
                }
                let mut before = 0.0;
                for step in 0..length {
                    let at = start + step * stride;
                    let here = self.density[at];
                    let after = if step + 1 < length {
                        self.density[at + stride]
                    } else {
                        0.0
                    };
                    self.density[at] = 0.25 * before + 0.5 * here + 0.25 * after;
                    before = here;
                }
            }
        }
    }

    fn density_at(&self, at: Vec3) -> f32 {
        self.nodes(at)
            .iter()
            .map(|&(node, share)| self.density[node] * share)
            .sum()
    }

    /// The way out of the leaves at `at`: as long as the share of the density
    /// lost over one cell that way.
    fn way_out(&self, at: Vec3) -> Vec3 {
        let here = self.density_at(at);
        if here <= 0.0 {
            return Vec3::ZERO;
        }
        let slope = Vec3::from_array(std::array::from_fn(|axis| {
            let step = Vec3::AXES[axis] * self.cell;
            self.density_at(at - step) - self.density_at(at + step)
        }));
        slope / (2.0 * here)
    }

    /// Light `card`, a leaf card posed in the plant, as a part of the crown.
    pub(super) fn light(&self, card: &mut Mesh) {
        let Some(VertexAttributeValues::Float32x3(corners)) =
            card.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            return;
        };
        let corners: Vec<Vec3> = corners.iter().map(|&at| at.into()).collect();
        let middle = corners.iter().sum::<Vec3>() / corners.len().max(1) as f32;
        let Some(VertexAttributeValues::Float32x3(normals)) =
            card.attribute_mut(Mesh::ATTRIBUTE_NORMAL)
        else {
            return;
        };
        let turned = normals
            .first()
            .is_some_and(|&face| Vec3::from(face).dot(self.way_out(middle)) < -LOOKS_IN);
        for (normal, at) in normals.iter_mut().zip(corners) {
            let own = Vec3::from(*normal) * if turned { -1.0 } else { 1.0 };
            let out = self.way_out(at);
            let steepness = (out.length() / STEEP).min(1.0);
            let out = (out.normalize_or_zero() + SKYWARD * Vec3::Y).normalize_or_zero();
            *normal = own
                .lerp(out, BENT * steepness)
                .try_normalize()
                .unwrap_or(own)
                .into();
        }
        if turned {
            match card.indices_mut() {
                Some(Indices::U32(indices)) => indices.reverse(),
                Some(Indices::U16(indices)) => indices.reverse(),
                None => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A leaf card of 0.7 by 1.0 m with its middle at `middle`, facing `face`.
    fn card(middle: Vec3, face: Vec3) -> Mesh {
        let turn = Quat::from_rotation_arc(Vec3::Z, face.normalize());
        let mut card = super::super::prop_mesh_geometry(crate::pds::PropMeshType::Twig);
        card.transform_by(
            Transform::from_translation(middle - turn * (0.5 * Vec3::Y)).with_rotation(turn),
        );
        card
    }

    fn corners(card: &Mesh, of: bevy::mesh::MeshVertexAttribute) -> Vec<Vec3> {
        match card.attribute(of) {
            Some(VertexAttributeValues::Float32x3(all)) => all.iter().map(|&v| v.into()).collect(),
            _ => panic!("a card has positions and normals"),
        }
    }

    /// The side `card`'s first triangle is seen from as its front.
    fn front(card: &Mesh) -> Vec3 {
        let at = corners(card, Mesh::ATTRIBUTE_POSITION);
        let mut round = card.indices().expect("a card has indices").iter();
        let [a, b, c] = std::array::from_fn(|_| at[round.next().expect("a triangle")]);
        (b - a).cross(c - a).normalize()
    }

    /// Leaves all through a ball of `radius` metres, five up: where each is,
    /// the way out of the ball there, and how far out it is (1 on its skin).
    fn ball(count: usize, radius: f32) -> Vec<(Vec3, Vec3, f32)> {
        (0..count)
            .map(|i| {
                let y = 1.0 - 2.0 * (i as f32 + 0.5) / count as f32;
                let turn = i as f32 * 2.399_963;
                let ring = (1.0 - y * y).sqrt();
                let out = Vec3::new(ring * turn.cos(), y, ring * turn.sin());
                // Not by the golden ratio, which the turn goes by: the two
                // together would wind the leaves up into a spiral.
                let depth = (i as f32 * 0.754_877_7).fract().cbrt();
                (5.0 * Vec3::Y + radius * depth * out, out, depth)
            })
            .collect()
    }

    /// The cards of a round head look every which way, some of them edge on
    /// and half of them inward. Lit as one body, those on its outside are lit
    /// as the ball they are on, and are seen from there as their front.
    #[test]
    fn a_round_head_is_lit_as_a_ball() {
        let leaves = ball(2000, 3.0);
        let cards: Vec<_> = leaves.iter().map(|&(at, ..)| (at, 0.7)).collect();
        let crown = Crown::of(&cards).expect("2000 cards are a crown");
        let (mut inward, mut agreed, mut seen) = (0, 0.0, 0);
        for (i, &(at, out, depth)) in leaves.iter().enumerate() {
            if depth < 0.9 {
                continue;
            }
            let every = i as f32 * 1.7;
            let face = Vec3::new(every.sin(), (every * 0.6).cos(), (every * 1.3).sin());
            let mut leaf = card(at, face);
            inward += usize::from(front(&leaf).dot(out) < 0.0);
            crown.light(&mut leaf);
            for normal in corners(&leaf, Mesh::ATTRIBUTE_NORMAL) {
                assert!((normal.length() - 1.0).abs() < 1e-4);
                assert!(normal.dot(out) > 0.2, "{normal} at {out}");
                agreed += normal.dot(out);
                seen += 1;
            }
            assert!(front(&leaf).dot(out) > -0.2, "card {i} shows its back");
        }
        assert!(inward > 100, "the cards looked every way before");
        // Cards lit by their own faces would come to a half.
        assert!(agreed / seen as f32 > 0.8, "{}", agreed / seen as f32);
    }

    /// In the middle of a flat spray there is no way out but the card's own:
    /// it keeps the light of its face.
    #[test]
    fn a_flat_spray_keeps_its_own_light() {
        let spray: Vec<(Vec3, f32)> = (0..400)
            .map(|i| (Vec3::new((i % 20) as f32, 0.0, (i / 20) as f32), 0.7))
            .collect();
        let crown = Crown::of(&spray).expect("400 cards are a crown");
        let mut leaf = card(Vec3::new(9.5, 0.0, 9.5), Vec3::Y);
        let before = corners(&leaf, Mesh::ATTRIBUTE_NORMAL);
        crown.light(&mut leaf);
        for (now, then) in corners(&leaf, Mesh::ATTRIBUTE_NORMAL).iter().zip(before) {
            assert!(now.dot(then) > 0.98, "{then} became {now}");
        }
    }

    /// A few leaves are no crown, nor are leaves all in one place or leaves
    /// that are nowhere.
    #[test]
    fn a_few_leaves_are_no_crown() {
        let few: Vec<_> = ball(LEAST_CARDS - 1, 1.0);
        let few: Vec<_> = few.into_iter().map(|(at, ..)| (at, 1.0)).collect();
        assert!(Crown::of(&few).is_none());
        assert!(Crown::of(&[(Vec3::ONE, 1.0); 40]).is_none());
        assert!(Crown::of(&[(Vec3::NAN, 1.0); 40]).is_none());
        assert!(Crown::of(&[(Vec3::X, 0.0); 40]).is_none());
    }
}
