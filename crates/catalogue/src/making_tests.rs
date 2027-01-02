//! The records' workbench and mesher over what the catalogue really builds: a tightened drawing is the same drawing, and
//! every part is lit as Bevy would light it. They stand here because the bench does not know the catalogue.

use bevy::math::DVec3;
use symbios_shape::FaceProfile;

use crate::ENTRIES;
use crate::making::tight::tight;
use crate::mesher::tangents::against::{Against, against_mikktspace};
use crate::pds::{Generator, GeneratorKind};

/// What a drawing draws: each box by its coat, its eight corners and the
/// line it is cut to.
fn drawn(kind: &GeneratorKind) -> Vec<(String, [DVec3; 8], Vec<[f64; 2]>)> {
    let model = kind.shape_def().expect("a Shape").derive();
    let model = model.unwrap_or_else(|_| panic!("a drawing derives"));
    let each = model.terminals.iter().map(|one| {
        let of = |v: symbios_shape::Vec3| DVec3::new(v.x, v.y, v.z);
        let corner = |i: usize| {
            let share = |bit: usize| (i >> bit & 1) as f64;
            of(one.scope.world_point(share(0), share(1), share(2)))
        };
        let coat = one.material.as_ref().map(|coat| coat.id.clone());
        let cut = match &one.face_profile {
            FaceProfile::Polygon(line) => line.iter().map(|p| [p.x, p.y]).collect(),
            FaceProfile::Taper(by) => vec![[*by; 2]],
            _ => Vec::new(),
        };
        (coat.unwrap_or_default(), std::array::from_fn(corner), cut)
    });
    each.collect()
}

/// A tightened drawing of a rich piece is the same drawing in fewer
/// bytes: as many boxes, each in its coat and within a few millimetres of
/// where it was. A book whose pages are not of a form it knows stays word
/// for word.
#[test]
fn a_tightened_drawing_draws_the_same() {
    const FAR: f64 = 0.006;
    let mut seen = 0;
    for slug in ["steampunk_monument", "steampunk_gateway"] {
        let entry = ENTRIES.iter().find(|entry| entry.slug() == slug);
        let mut nodes = vec![entry.expect(slug).build("")];
        while let Some(mut node) = nodes.pop() {
            nodes.append(&mut node.children);
            let before = node.kind.clone();
            let GeneratorKind::Shape { solid_meshes, .. } = &before else {
                continue;
            };
            if solid_meshes[..] != ["None"] {
                continue;
            }
            let after = tight(node).kind;
            let said = |kind: &GeneratorKind| match kind {
                GeneratorKind::Shape { grammar_source, .. } => grammar_source.clone(),
                _ => String::new(),
            };
            let [was, is] = [said(&before), said(&after)];
            if was == is {
                continue;
            }
            assert!(is.len() < was.len(), "{slug}: no shorter");
            let [old, mut new] = [drawn(&before), drawn(&after)];
            assert_eq!(old.len(), new.len(), "{slug}");
            for (coat, corners, cut) in old {
                let same = new.iter().position(|(other, at, line)| {
                    let near = |(a, b): (&DVec3, &DVec3)| a.distance(*b) < FAR;
                    *other == coat && *line == cut && corners.iter().zip(at).all(near)
                });
                let same = same.unwrap_or_else(|| panic!("{slug}: lost {coat} {corners:?}"));
                new.swap_remove(same);
            }
            seen += 1;
        }
    }
    assert!(
        seen > 5,
        "only {seen} drawings of these pieces were tightened"
    );
}

/// And on what the catalogue is really made of, a twenty-fifth of its
/// 15,000 different parts.
///
/// A single part may be further off: a coarse disc or lump is mostly its two
/// poles, where the textures' direction is anybody's. Of all 14,965 parts of
/// 2027-01-01 ten had more than a tenth of their corners turned, the worst 0.21.
#[test]
fn the_catalogues_parts_take_mikktspaces_tangents() {
    let mut all = Against::default();
    let mut seen = std::collections::HashSet::new();
    for entry in crate::ENTRIES {
        let mut stack = vec![entry.build("did:test:tangents")];
        while let Some(Generator { kind, children, .. }) = stack.pop() {
            stack.extend(children);
            if !kind.is_primitive() || !seen.insert(format!("{kind:?}")) || seen.len() % 25 != 0 {
                continue;
            }
            let found = against_mikktspace(&crate::mesher::build_primitive_mesh(&kind).mesh);
            assert!(
                found.share(found.mirrored + found.turned) < 0.25,
                "a {} of {} is lit from elsewhere: {found:?}",
                kind.kind_tag(),
                entry.slug()
            );
            all.add(&found);
        }
    }
    assert!(all.corners > 300_000, "{all:?}");
    assert!(all.share(all.same) > 0.995, "{all:?}");
    assert!(all.share(all.mirrored + all.turned) < 0.001, "{all:?}");
}
