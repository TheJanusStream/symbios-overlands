//! Lists to read while a vehicle is being drawn: what each of her parts costs
//! once the game has spawned her. They stand here and not beside the builders,
//! because only the game can say what a drawn thing costs.

use super::visuals::{spawn_path_app, weigh};
use crate::pds::avatar::AvatarRecord;
use crate::pds::generator::Generator;

/// What each part of a seeded airplane costs in triangles and draws, the
/// seeds named in `SEED`.
#[test]
#[ignore = "a probe: it prints and holds nothing"]
fn probe_where_an_airplane_spends_her_triangles() {
    let seeds = std::env::var("SEED").unwrap_or_else(|_| "169,39,242,322".to_string());
    for seed in seeds.split(',') {
        let mut record = crate::vehicles::avatar_for_seed(seed.parse().expect("a number"));
        record.sanitize();
        let weigh = |record: &AvatarRecord| {
            let mut app = spawn_path_app();
            let chassis = weigh::spawned(&mut app, &record.body);
            let cost = weigh::cost(&app, chassis);
            [cost.triangles, cost.draws]
        };
        println!("SPENDS {seed} whole {:?}", weigh(&record));
        let all = record.body.visuals().expect("a tree").children.clone();
        record.body.visuals_mut().expect("a tree").children.clear();
        let bare = weigh(&record);
        for (i, child) in all.into_iter().enumerate() {
            let kind = child.kind.kind_tag();
            let at = child.transform.translation.0;
            record.body.visuals_mut().expect("a tree").children = vec![child];
            let [tris, draws] = weigh(&record);
            println!(
                "SPENDS {seed} 0/{i} {kind} {at:.2?}: {}, {}",
                tris - bare[0],
                draws - bare[1]
            );
        }
    }
}

/// Where a helicopter's triangles and draws go: what each part of the avatar
/// seeds `SEED` costs through the game's own spawn path, the whole first.
#[test]
#[ignore = "a probe: it prints and holds nothing"]
fn probe_where_a_helicopter_spends_her_triangles() {
    let seeds = std::env::var("SEED").unwrap_or_else(|_| "9,162,14,30,22".to_string());
    for seed in seeds.split(',') {
        let mut record = crate::vehicles::avatar_for_seed(seed.parse().expect("a number"));
        record.sanitize();
        let weigh = |record: &AvatarRecord| {
            let mut app = spawn_path_app();
            let chassis = weigh::spawned(&mut app, &record.body);
            let cost = weigh::cost(&app, chassis);
            [cost.triangles, cost.draws]
        };
        println!("SPENDS {seed} whole {:?}", weigh(&record));
        let all = record.body.visuals().expect("a tree").children.clone();
        record.body.visuals_mut().expect("a tree").children.clear();
        let bare = weigh(&record);
        for (i, child) in all.into_iter().enumerate() {
            let kind = child.kind.kind_tag();
            let at = child.transform.translation.0;
            record.body.visuals_mut().expect("a tree").children = vec![child];
            let [tris, draws] = weigh(&record);
            println!(
                "SPENDS {seed} 0/{i} {kind} {at:.2?}: {}, {}",
                tris - bare[0],
                draws - bare[1]
            );
        }
    }
}

/// Where a craft's triangles go: what each part of the avatar seed `SEED`
/// draws, the whole of her first.
#[test]
#[ignore = "a list to read while a craft is being drawn, not a guard"]
fn probe_where_a_craft_spends_her_triangles() {
    let seeds = std::env::var("SEED").unwrap_or_else(|_| "352".to_string());
    for seed in seeds.split(',') {
        let mut record = crate::vehicles::avatar_for_seed(seed.parse().expect("a number"));
        record.sanitize();
        let weigh = |record: &AvatarRecord| {
            let mut app = spawn_path_app();
            let chassis = weigh::spawned(&mut app, &record.body);
            weigh::cost(&app, chassis).triangles
        };
        println!("WEIGH {seed} whole {}", weigh(&record));
        let all = record.body.visuals().expect("a tree").children.clone();
        record.body.visuals_mut().expect("a tree").children.clear();
        let bare = weigh(&record);
        println!("WEIGH {seed} root {bare}");
        for (i, child) in all.into_iter().enumerate() {
            let kind = child.kind.kind_tag();
            record.body.visuals_mut().expect("a tree").children = vec![child];
            println!("WEIGH {seed} 0/{i} {kind} {}", weigh(&record) - bare);
        }
    }
}

/// Where a craft's triangles go: what each part of the avatar seeds
/// `SEED` draws, and of a grammar what it draws most of, by its shape and
/// its size to the centimetre.
#[test]
#[ignore = "a list to read while a craft is being drawn, not a guard"]
fn probe_where_a_skiff_spends_her_triangles() {
    fn terminals(g: &Generator) {
        let model = g.kind.shape_def().and_then(|def| def.derive().ok());
        let mut kinds = std::collections::BTreeMap::new();
        for t in model.iter().flat_map(|m| &m.terminals) {
            let s = t.scope.size * 100.0;
            let coat = t.material.as_ref().map_or("", |m| m.id.as_str());
            let profile = format!("{:?}", t.face_profile);
            let key = format!(
                "{} {coat} {:.0}x{:.0}x{:.0} {}",
                t.mesh_id,
                s.x.abs(),
                s.y.abs(),
                s.z.abs(),
                &profile[..profile.len().min(9)]
            );
            *kinds.entry(key).or_insert(0) += 1;
        }
        let mut kinds: Vec<_> = kinds.into_iter().collect();
        kinds.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        for (kind, n) in kinds.iter().take(14) {
            println!("WEIGH      {n:4} {kind}");
        }
        g.children.iter().for_each(terminals);
    }
    let seeds = std::env::var("SEED").unwrap_or_else(|_| "216".to_string());
    for seed in seeds.split(',') {
        let mut record = crate::vehicles::avatar_for_seed(seed.parse().expect("a number"));
        record.sanitize();
        let cost = |record: &AvatarRecord| {
            let mut app = spawn_path_app();
            let chassis = weigh::spawned(&mut app, &record.body);
            let cost = weigh::cost(&app, chassis);
            [cost.triangles, cost.draws]
        };
        println!("WEIGH {seed} whole {:?}", cost(&record));
        let all = record.body.visuals().expect("a tree").children.clone();
        record.body.visuals_mut().expect("a tree").children.clear();
        let bare = cost(&record);
        for (i, child) in all.into_iter().enumerate() {
            let kind = child.kind.kind_tag();
            record.body.visuals_mut().expect("a tree").children = vec![child.clone()];
            let [triangles, draws] = cost(&record);
            println!(
                "WEIGH {seed} 0/{i} {kind} {} triangles, {} draws",
                triangles - bare[0],
                draws - bare[1]
            );
            terminals(&child);
        }
    }
}

/// What each seeded craft of a type costs, read off the real spawn path:
/// her saved record, her nodes, the meshes she hangs in the world, the
/// draws they are (different pairs of mesh and material) and their
/// triangles, how long the first spawn of her takes, and at last the most
/// of each. `CRAFT=<slug>` picks the type, `COUNT=<n>` how many seeds
/// (30), and `test.sh probe_what_a_craft_costs --ignored --nocapture`
/// prints it.
#[test]
#[ignore = "a probe: prints what a craft type costs; CRAFT=<slug> COUNT=<n>"]
fn probe_what_a_craft_costs() {
    use crate::pds::record_size::serialized_record_bytes;
    use crate::seeded::CraftType;
    let craft = std::env::var("CRAFT").unwrap_or_else(|_| "sloop".to_string());
    let count = std::env::var("COUNT").map_or(30, |n| n.parse().expect("a number"));
    let slug = |s: u64| match CraftType::for_seed(s)? {
        CraftType::Boat(t) => Some(t.slug()),
        CraftType::Skiff(t) => Some(t.slug()),
        CraftType::Helicopter(t) => Some(t.slug()),
        CraftType::Airplane(t) => Some(t.slug()),
        CraftType::Airship(t) => Some(t.slug()),
    };
    fn nodes(g: &Generator) -> usize {
        1 + g.children.iter().map(nodes).sum::<usize>()
    }
    let mut rows: Vec<[usize; 6]> = Vec::new();
    println!("COST seed bytes nodes parts draws triangles spawn_us");
    for seed in (0u64..200_000)
        .filter(|&s| slug(s) == Some(craft.as_str()))
        .take(count)
    {
        let mut record = crate::vehicles::avatar_for_seed(seed);
        record.sanitize();
        let bytes = serialized_record_bytes(&record).expect("a record serializes");
        let mut app = spawn_path_app();
        let start = std::time::Instant::now();
        let chassis = weigh::spawned(&mut app, &record.body);
        let took = start.elapsed().as_micros() as usize;
        let cost = weigh::cost(&app, chassis);
        let visuals = record.body.visuals().expect("a craft is a tree");
        let row = [
            bytes,
            nodes(visuals),
            cost.parts,
            cost.draws,
            cost.triangles,
            took,
        ];
        println!("COST {seed} {}", row.map(|v| v.to_string()).join(" "));
        rows.push(row);
    }
    assert!(!rows.is_empty(), "no seed draws a {craft}");
    let most: Vec<String> = (0..6)
        .map(|k| rows.iter().map(|r| r[k]).max().unwrap_or(0).to_string())
        .collect();
    let mean: Vec<String> = (0..6)
        .map(|k| (rows.iter().map(|r| r[k]).sum::<usize>() / rows.len()).to_string())
        .collect();
    println!("COST most {}", most.join(" "));
    println!("COST mean {}", mean.join(" "));
}
