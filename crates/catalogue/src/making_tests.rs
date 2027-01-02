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

/// Each box of a tree's own drawing, or the middle of its one shape.
fn middles(part: &Generator) -> Vec<DVec3> {
    let at = &part.transform;
    let [x, y, z, w] = at.rotation.0.map(f64::from);
    let turn = bevy::math::DQuat::from_xyzw(x, y, z, w).normalize();
    let home = DVec3::from_array(at.translation.0.map(f64::from));
    let scale = DVec3::from_array(at.scale.0.map(f64::from));
    let own = match &part.kind {
        GeneratorKind::Shape { .. } => (drawn(&part.kind).into_iter())
            .map(|(_, corners, _)| corners.iter().sum::<DVec3>() / 8.0)
            .collect(),
        GeneratorKind::Spine { points, .. } => {
            let along = points
                .iter()
                .map(|p| DVec3::from_array(p.position.0.map(f64::from)));
            vec![along.sum::<DVec3>() / points.len() as f64]
        }
        _ => vec![DVec3::ZERO],
    };
    own.into_iter()
        .map(|at| home + turn * (at * scale))
        .collect()
}

/// Binding loses nothing, over the whole catalogue: every book of every
/// entry parses and derives, and has a piece wherever one of its parts had
/// one. A book that does neither draws nothing at all, and says so in a log
/// that nobody reads; and a call whose rule is lost draws a box of no kind.
/// No rule has a name that the grammar reads in a way of its own.
#[test]
fn what_is_bound_draws_what_its_parts_drew() {
    const FAR: f64 = 0.02;
    let (mut books, mut faults) = (0, Vec::new());
    for entry in ENTRIES {
        let slug = entry.slug();
        let (tree, all) = crate::making::watch::watched(|| entry.build("did:test:bound"));
        let mut nodes = vec![&tree];
        while let Some(node) = nodes.pop() {
            nodes.extend(&node.children);
            let GeneratorKind::Shape { grammar_source, .. } = &node.kind else {
                continue;
            };
            let heads = grammar_source
                .lines()
                .filter_map(|line| line.split_once("-->"));
            for (head, _) in heads {
                let name = head.split('(').next().unwrap_or_default().trim();
                if crate::making::meant(name) {
                    faults.push(format!("{slug}: a rule is called {name}"));
                }
            }
            match node.kind.shape_def().expect("a Shape").derive() {
                Err(why) => faults.push(format!("{slug}: draws nothing: {:.160}", why.message())),
                Ok(_) => books += 1,
            }
        }
        for bound in all {
            let broken = (bound.books.iter())
                .filter_map(|book| book.kind.shape_def()?.derive().err())
                .count();
            if broken > 0 {
                faults.push(format!("{slug}: {broken} of its books draw nothing"));
                continue;
            }
            for book in &bound.books {
                let def = book.kind.shape_def().expect("a book");
                let Ok(model) = def.derive() else { continue };
                let said = |mesh: &str| def.grammar_source.contains(&format!("I(\"{mesh}\")"));
                let lost = model.terminals.iter().find(|one| !said(&one.mesh_id));
                if let Some(lost) = lost {
                    faults.push(format!("{slug}: no rule is called {}", lost.mesh_id));
                }
            }
            // A heap thrown by chance is thrown anew in another place.
            let thrown = |part: &Generator| match &part.kind {
                GeneratorKind::Shape { grammar_source, .. } => {
                    grammar_source.contains("% ") || grammar_source.contains("rand(")
                }
                _ => false,
            };
            if bound.parts.iter().any(thrown) {
                continue;
            }
            let mut there: Vec<DVec3> = bound.books.iter().flat_map(middles).collect();
            let were: Vec<DVec3> = bound.parts.iter().flat_map(middles).collect();
            let (had, has) = (were.len(), there.len());
            let gone = were.into_iter().filter(|at| {
                let far = |other: &DVec3| other.distance(*at);
                let near = there.iter().map(far).enumerate();
                let near = near.min_by(|(_, a), (_, b)| a.total_cmp(b));
                near.is_none_or(|(nth, far)| {
                    there.swap_remove(nth);
                    far >= FAR
                })
            });
            let gone = gone.count();
            if gone > 0 || had != has {
                faults.push(format!(
                    "{slug}: {had} pieces, bound {has}, and {gone} gone"
                ));
            }
        }
    }
    assert!(books > 500, "only {books} drawings");
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// And on what the catalogue is really made of, every different part of it: a
/// share of them would be another share with each new house, and red by chance.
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
            if !kind.is_primitive() || !seen.insert(format!("{kind:?}")) {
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
    assert!(all.corners > 5_000_000, "{all:?}");
    assert!(all.share(all.same) > 0.995, "{all:?}");
    assert!(all.share(all.mirrored + all.turned) < 0.001, "{all:?}");
}
