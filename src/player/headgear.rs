//! What a person's headgear does to the hair under it.
//!
//! A prop worn on the crown is hung on the finished body, so the engine, which
//! grows the hair, knows nothing of it: a full head of hair comes straight
//! through a helmet. A body is therefore built for the hat it is about to wear
//! ([`symbios_avatar::AvatarConfig::hat`]), and this says which kind that is.
//! Nothing on a worn prop's record names one, so it is read off the prop as it
//! is drawn: a circlet goes round the head and leaves it open, a helmet closes
//! over it.

use bevy::math::{Affine3A, Vec2, Vec3};
use bevy::mesh::{Indices, Mesh, VertexAttributeValues};
use bevy::prelude::Transform;
use symbios_avatar::{Hat, Socket};

use crate::mesher::build_primitive_mesh;
use crate::pds::avatar::{EngineAvatarRecord, ResolvedAttachment, RiggedKind, dresses};
use crate::pds::{AttachmentRecord, Generator};

/// Half the breadth a prop that declares no fit has to have, both ways, to be
/// a hat and not a flower or a feather, metres.
const HAT_HALF: f32 = 0.07;

/// How far over its band a fitted prop has to stand to cover the head and not
/// only go round it, by the band's own radius.
const OVER: f32 = 0.15;

/// The hat `body` is dressed in, for its build; `None` for a bare head, and
/// for a beast or a bird, whose hair is not a person's.
pub fn hat_worn(body: &EngineAvatarRecord, worn: &[ResolvedAttachment]) -> Option<Hat> {
    hat_among(body, worn, hat_of)
}

/// [`hat_worn`] for whoever asks frame after frame: each prop is looked at
/// once, and its answer kept.
#[derive(Default)]
pub(crate) struct HatMemo(Vec<(AttachmentRecord, Option<Hat>)>);

impl HatMemo {
    /// How many props are kept, the oldest going first: a full room's hats.
    const KEPT: usize = 32;

    pub(crate) fn hat_worn(
        &mut self,
        body: &EngineAvatarRecord,
        worn: &[ResolvedAttachment],
    ) -> Option<Hat> {
        hat_among(body, worn, |record| {
            if let Some((_, hat)) = self.0.iter().find(|(known, _)| known == record) {
                return *hat;
            }
            let hat = hat_of(record);
            if self.0.len() == Self::KEPT {
                self.0.remove(0);
            }
            self.0.push((record.clone(), hat));
            hat
        })
    }
}

/// The hat among `worn`, with `look` saying what one prop is.
fn hat_among(
    body: &EngineAvatarRecord,
    worn: &[ResolvedAttachment],
    mut look: impl FnMut(&AttachmentRecord) -> Option<Hat>,
) -> Option<Hat> {
    let crown = Socket::Crown.name();
    let mut on_the_crown = worn
        .iter()
        .map(|attachment| &attachment.record)
        .filter(|record| record.socket == crown)
        .peekable();
    on_the_crown.peek()?;
    let kind = RiggedKind::of_record(body);
    if kind != RiggedKind::Person {
        return None;
    }
    let mut found = None;
    for record in on_the_crown {
        if !dresses(kind, Socket::Crown, record.fit_beast_mm) {
            continue;
        }
        match look(record) {
            Some(Hat::Cap) => return Some(Hat::Cap),
            Some(Hat::Band) => found = Some(Hat::Band),
            None => {}
        }
    }
    found
}

/// What one prop is on a head: a cap when it closes over most of what it goes
/// round, a band when it only declares that it goes round it.
fn hat_of(record: &AttachmentRecord) -> Option<Hat> {
    let mut drawn = Vec::new();
    triangles(&record.item, Affine3A::IDENTITY, &mut drawn);
    let fitted = record.fit_band_mm != 0;
    let (radius, floor) = if fitted {
        let radius = record.fit_band_mm as f32 / 2000.0;
        (radius, radius * OVER)
    } else {
        let scale = Transform::from(&record.offset).scale.abs();
        let half = drawn
            .iter()
            .flatten()
            .fold(Vec3::ZERO, |most, corner| most.max(corner.abs()));
        let sized = half * scale;
        if sized.x.min(sized.z) < HAT_HALF {
            return None;
        }
        (half.x.min(half.z), f32::NEG_INFINITY)
    };
    let half = radius * 0.5;
    let covered = [
        Vec2::ZERO,
        Vec2::new(half, 0.0),
        Vec2::new(-half, 0.0),
        Vec2::new(0.0, half),
        Vec2::new(0.0, -half),
    ]
    .into_iter()
    .filter(|&at| {
        drawn
            .iter()
            .any(|triangle| height_at(triangle, at).is_some_and(|height| height > floor))
    })
    .count();
    if covered >= 3 {
        Some(Hat::Cap)
    } else {
        fitted.then_some(Hat::Band)
    }
}

/// Every triangle `item` draws as a primitive, in the frame it is worn in. A
/// grammar's shapes are left out: they need the world's own build.
fn triangles(item: &Generator, parent: Affine3A, out: &mut Vec<[Vec3; 3]>) {
    let here = parent * Transform::from(&item.transform).compute_affine();
    if item.kind.is_primitive() {
        let mesh = build_primitive_mesh(&item.kind).mesh;
        if let Some(VertexAttributeValues::Float32x3(corners)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        {
            let at = |index: usize| {
                corners
                    .get(index)
                    .map(|&corner| here.transform_point3(Vec3::from(corner)))
            };
            let order: Vec<usize> = match mesh.indices() {
                Some(Indices::U32(order)) => order.iter().map(|&i| i as usize).collect(),
                Some(Indices::U16(order)) => order.iter().map(|&i| usize::from(i)).collect(),
                None => (0..corners.len()).collect(),
            };
            out.extend(
                order
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .filter_map(|&[a, b, c]| Some([at(a)?, at(b)?, at(c)?])),
            );
        }
    }
    for child in &item.children {
        triangles(child, here, out);
    }
}

/// How high `triangle` lies over the point `at` of the level plane, if it lies
/// over it at all.
fn height_at(triangle: &[Vec3; 3], at: Vec2) -> Option<f32> {
    let [a, b, c] = triangle.map(|corner| Vec2::new(corner.x, corner.z));
    let area = (b - a).perp_dot(c - a);
    if area.abs() < 1.0e-12 {
        return None;
    }
    let share_b = (at - a).perp_dot(c - a) / area;
    let share_c = (b - a).perp_dot(at - a) / area;
    let share_a = 1.0 - share_b - share_c;
    (share_a >= 0.0 && share_b >= 0.0 && share_c >= 0.0)
        .then(|| triangle[0].y * share_a + triangle[1].y * share_b + triangle[2].y * share_c)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn worn(slug: &str) -> ResolvedAttachment {
        let entry = crate::catalogue::by_slug(slug).expect("a catalogue piece");
        let socket = entry.wear_socket().expect("a piece to wear");
        ResolvedAttachment {
            rkey: slug.into(),
            record: AttachmentRecord::with_fit(
                entry.build("did:plc:hat"),
                socket,
                entry.wear_fit(),
            ),
        }
    }

    fn person() -> EngineAvatarRecord {
        EngineAvatarRecord::new("Hat", symbios_avatar::Archetype::default())
    }

    #[test]
    fn a_circlet_is_a_band_a_helmet_a_cap_and_a_satchel_neither() {
        let hat = |slugs: &[&str]| {
            let worn: Vec<_> = slugs.iter().map(|slug| worn(slug)).collect();
            hat_worn(&person(), &worn)
        };
        assert_eq!(hat(&[]), None);
        assert_eq!(hat(&["satchel", "sashimono"]), None);
        assert_eq!(hat(&["satchel", "circlet"]), Some(Hat::Band));
        assert_eq!(hat(&["headlamp_helmet"]), Some(Hat::Cap));
        assert_eq!(hat(&["circlet", "headlamp_helmet"]), Some(Hat::Cap));
    }

    #[test]
    fn a_hat_that_declares_no_fit_is_known_by_its_breadth() {
        let mut helmet = worn("headlamp_helmet");
        helmet.record.fit_band_mm = 0;
        assert_eq!(hat_worn(&person(), &[helmet.clone()]), Some(Hat::Cap));
        helmet.record.offset.scale = crate::pds::Fp3([0.3; 3]);
        assert_eq!(
            hat_worn(&person(), &[helmet]),
            None,
            "a toy helmet pinned in the hair is no hat"
        );
    }

    #[test]
    fn a_hat_is_looked_at_once() {
        let (person, helmet) = (person(), worn("headlamp_helmet"));
        let mut memo = HatMemo::default();
        for _ in 0..3 {
            assert_eq!(
                memo.hat_worn(&person, std::slice::from_ref(&helmet)),
                Some(Hat::Cap)
            );
        }
        assert_eq!(memo.0.len(), 1);
        // The same helmet made a toy is another prop, with another answer.
        for step in 0..2 * HatMemo::KEPT {
            let mut toy = helmet.clone();
            toy.record.fit_band_mm = 0;
            toy.record.offset.scale = crate::pds::Fp3([0.001 * (step + 1) as f32; 3]);
            assert_eq!(memo.hat_worn(&person, &[toy]), None);
        }
        assert_eq!(memo.0.len(), HatMemo::KEPT, "and the oldest are let go");
    }

    /// Somebody dressed in a top hat who puts a helmet on wears the helmet
    /// alone, and stands in the top hat again when it comes off: the outfit is
    /// never told, only the body built beside it.
    #[test]
    fn a_hat_put_on_goes_before_the_outfits_own() {
        let mut dressed = person();
        dressed.outfit.head.style = "tophat".into();
        let cloth_of = |body: &EngineAvatarRecord, props: &[ResolvedAttachment]| {
            let hat = hat_worn(body, props);
            let job = crate::player::visuals::rigged_build_job(body, 64, hat);
            let crate::offload::GenResult::Avatar(built) = job.run() else {
                panic!("a build answers with a body");
            };
            let built = built.expect("a body");
            let cloth = built
                .meshes
                .iter()
                .filter(|part| part.kind == symbios_avatar::MeshKind::Cloth);
            cloth
                .flat_map(|part| part.mesh.positions.iter().copied())
                .collect::<Vec<_>>()
        };
        let up_to = |cloth: &[Vec3]| cloth.iter().map(|at| at.y).fold(f32::MIN, f32::max);
        let own = cloth_of(&dressed, &[]);
        let bare = cloth_of(&person(), &[]);
        assert!(up_to(&own) > up_to(&bare) + 0.2, "a top hat stands tall");
        let helmet = [worn("headlamp_helmet")];
        let under_it = cloth_of(&dressed, &helmet);
        assert!(under_it == cloth_of(&person(), &helmet), "nothing of it");
        assert!(cloth_of(&dressed, &[]) == own, "and it is back");
        assert_eq!(dressed.outfit.head.style, "tophat");
    }

    #[test]
    fn a_beast_wears_no_persons_hat() {
        let beast = EngineAvatarRecord::new(
            "Beast",
            symbios_avatar::Archetype::Animal(Default::default()),
        );
        assert_eq!(hat_worn(&beast, &[worn("headlamp_helmet")]), None);
    }
}
