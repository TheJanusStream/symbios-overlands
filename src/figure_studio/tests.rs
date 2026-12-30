//! The studio through the game's own spawn path, with no renderer: what is stood up, what stays, and that nothing does
//! when nobody asks.

use bevy::camera::visibility::{RenderLayers, VisibilityPlugin};
use bevy::ecs::system::RunSystemOnce;

use super::*;
use crate::seeded::{AvatarHolds, AvatarKind, ChassisFamily};

fn app() -> App {
    let mut app = crate::player::visuals::spawn_path_app();
    app.add_plugins((
        bevy::transform::TransformPlugin,
        VisibilityPlugin,
        bevy_symbios_avatar::AvatarPlugin,
    ))
    .init_resource::<EguiUserTextures>()
    .add_plugins(FigureStudioPlugin);
    app
}

fn studio(app: &App) -> &FigureStudio {
    app.world().resource::<FigureStudio>()
}

/// A recipe of `kind`, the first the dice give.
fn of(kind: AvatarKind) -> AvatarRecipe {
    let mut held = AvatarRecipe::for_seed(1);
    held.kind = kind;
    let holds = AvatarHolds {
        kind: crate::seeded::Hold::Exact,
        ..Default::default()
    };
    held.rolled(7, &holds)
}

fn some_of(chassis: ChassisFamily) -> AvatarRecipe {
    of(AvatarKind::all_of(chassis)[0])
}

/// Ask for `sitters` in every frame until each has its picture.
fn draw(app: &mut App, sitters: &[Sitter]) -> Vec<Figure> {
    let began = std::time::Instant::now();
    loop {
        let mut studio = app.world_mut().resource_mut::<FigureStudio>();
        let tickets: Vec<Ticket> = sitters.iter().map(|s| studio.ask(s)).collect();
        let figures: Vec<Figure> = tickets
            .iter()
            .map(|&t| studio.figure(t).cloned().expect("it was asked for"))
            .collect();
        assert!(studio.standing() <= 1, "one figure at a time");
        if figures.iter().all(|f| f.picture.is_some()) {
            return figures;
        }
        assert!(
            began.elapsed().as_secs() < 90,
            "no picture yet: {figures:?}"
        );
        app.update();
    }
}

/// Cameras, lamps and everything on the studio's layer.
fn left_over(app: &mut App) -> (usize, usize, usize) {
    let world = app.world_mut();
    let layer = RenderLayers::layer(FIGURE_LAYER);
    (
        world.query::<&Camera>().iter(world).count(),
        world.query::<&PointLight>().iter(world).count(),
        world
            .query::<&RenderLayers>()
            .iter(world)
            .filter(|on| **on == layer)
            .count(),
    )
}

/// A person, an animal of each family and a craft all come out, named, and the stage is empty after them.
#[test]
fn every_kind_of_avatar_has_its_picture_and_leaves_nothing_behind() {
    let mut app = app();
    assert_eq!(
        left_over(&mut app),
        (0, 0, 0),
        "nothing before anybody asks"
    );
    let sitters: Vec<Sitter> = [
        ChassisFamily::Humanoid,
        ChassisFamily::Beast,
        ChassisFamily::Winged,
        ChassisFamily::Dinosaur,
        ChassisFamily::Bug,
        ChassisFamily::Boat,
    ]
    .map(|chassis| Sitter::from(&some_of(chassis)))
    .to_vec();
    let figures = draw(&mut app, &sitters);
    for figure in &figures {
        let words = figure.words.as_ref().expect("a rolled avatar has words");
        assert!(!words.name.is_empty() && !figure.failed);
    }
    app.update();
    assert_eq!(left_over(&mut app), (0, 0, 0));
    assert!(!studio(&app).busy(), "and nothing is left to do");
    // Asked for again, it is there at once.
    let ticket = app
        .world_mut()
        .resource_mut::<FigureStudio>()
        .ask(&sitters[0]);
    assert!(
        studio(&app)
            .figure(ticket)
            .is_some_and(|f| f.picture.is_some())
    );
    assert!(!studio(&app).busy());
}

/// A craft cut into pieces is the craft: the same meshes in the same places as when she is spawned whole.
#[test]
fn a_craft_in_pieces_is_the_craft_whole() {
    use crate::player::visuals::{AvatarSpawnDeps, spawn_visual_tree};

    /// Where every mesh under `root` is, to the millimetre, in an order of its own.
    fn meshes(app: &mut App, root: Entity) -> Vec<[i32; 12]> {
        app.update();
        let world = app.world_mut();
        let mut under = vec![root];
        let mut found = Vec::new();
        while let Some(at) = under.pop() {
            if let Some(children) = world.get::<Children>(at) {
                under.extend(children.iter());
            }
            if world.get::<Mesh3d>(at).is_some() {
                let placed = world.get::<GlobalTransform>(at).expect("placed").affine();
                found.push(placed.to_cols_array().map(|n| (n * 1000.0).round() as i32));
            }
        }
        found.sort_unstable();
        found
    }

    let mut app = app();
    for chassis in [
        ChassisFamily::Boat,
        ChassisFamily::Airplane,
        ChassisFamily::Skiff,
    ] {
        let record = crate::vehicles::avatar_for_recipe(&some_of(chassis));
        let tree = record.body.visuals().expect("a craft").clone();
        let mut still = tree.clone();
        crate::world_builder::instances::strip_for_distance(&mut still);
        let whole = app
            .world_mut()
            .spawn((Transform::default(), Visibility::default()))
            .id();
        app.world_mut()
            .run_system_once(
                move |mut commands: Commands,
                      mut meshes: ResMut<Assets<Mesh>>,
                      mut materials: ResMut<Assets<StandardMaterial>>,
                      mut images: ResMut<Assets<Image>>,
                      mut deps: AvatarSpawnDeps| {
                    spawn_visual_tree(
                        &mut commands,
                        whole,
                        &still,
                        &mut meshes,
                        &mut materials,
                        &mut images,
                        &mut deps,
                        false,
                        None,
                    );
                },
            )
            .expect("spawns");
        let whole = meshes(&mut app, whole);
        let stage = app
            .world_mut()
            .spawn((Transform::default(), Visibility::default()))
            .id();
        app.world_mut()
            .run_system_once(move |mut kit: Kit| sitting::all_at_once(&mut kit, &tree, stage))
            .expect("spawns");
        let pieces = meshes(&mut app, stage);
        assert!(
            whole.len() > 20,
            "{chassis:?}: a craft of {} parts",
            whole.len()
        );
        // Two roundings of one place may differ by a millimetre.
        assert_eq!(whole.len(), pieces.len(), "{chassis:?}");
        for (a, b) in whole.iter().zip(&pieces) {
            assert!(
                a.iter().zip(b).all(|(a, b)| (a - b).abs() <= 2),
                "{chassis:?}: {a:?} {b:?}"
            );
        }
    }
}

/// What nobody asks for any more is not begun: eight rolls in a row draw the last eight figures, not sixty-four.
#[test]
fn a_roll_that_was_rolled_over_is_let_go() {
    let mut app = app();
    let old: Vec<Sitter> = (0..8)
        .map(|n| Sitter::from(&AvatarRecipe::for_seed(n)))
        .collect();
    let new = Sitter::from(&some_of(ChassisFamily::Boat));
    for sitter in &old {
        app.world_mut().resource_mut::<FigureStudio>().ask(sitter);
    }
    draw(&mut app, &[new]);
    for _ in 0..A_WHILE + 2 {
        app.update();
    }
    let studio = studio(&app);
    let begun = old
        .iter()
        .filter(|s| studio.figure(s.ticket).is_some())
        .count();
    assert!(begun <= 3, "{begun} of the old roll are still kept");
    assert!(!studio.busy() || studio.standing() == 1);
}

/// The large figure is drawn while it is turned and is a still picture between; when nobody looks, it goes.
#[test]
fn the_large_figure_costs_only_its_turning() {
    let mut app = app();
    let sitter = Sitter::from(&some_of(ChassisFamily::Humanoid));
    let stand = |app: &mut App, look: Look| {
        app.world_mut()
            .resource_mut::<FigureStudio>()
            .stand(&sitter, look);
        app.update();
    };
    let began = std::time::Instant::now();
    while studio(&app).large().is_none() {
        stand(&mut app, Look::default());
        assert!(began.elapsed().as_secs() < 90);
    }
    let draws = |app: &mut App| {
        let world = app.world_mut();
        world
            .query::<&Camera>()
            .iter(world)
            .filter(|c| c.is_active)
            .count()
    };
    stand(&mut app, Look::default());
    stand(&mut app, Look::default());
    assert_eq!(draws(&mut app), 0, "it stands still");
    stand(
        &mut app,
        Look {
            turned: 0.4,
            near: 0.0,
        },
    );
    assert_eq!(draws(&mut app), 1, "it is turned");
    stand(
        &mut app,
        Look {
            turned: 0.4,
            near: 0.0,
        },
    );
    stand(
        &mut app,
        Look {
            turned: 0.4,
            near: 0.0,
        },
    );
    assert_eq!(draws(&mut app), 0, "and stands still again");
    for _ in 0..A_WHILE + 3 {
        app.update();
    }
    assert!(studio(&app).large().is_none() && !studio(&app).busy());
    assert_eq!(left_over(&mut app), (0, 0, 0));
}

/// The store is as large as it says, and it is the longest unseen that goes.
#[test]
fn an_earlier_roll_is_kept_up_to_a_limit() {
    let mut studio = FigureStudio::default();
    let mut textures = EguiUserTextures::default();
    let mut images = Assets::<Image>::default();
    let sitters: Vec<Sitter> = (0..KEPT as u64 + 9)
        .map(|n| Sitter::from(&AvatarRecipe::for_seed(n)))
        .collect();
    for sitter in &sitters {
        studio.frame += 1;
        let ticket = studio.ask(sitter);
        let entry = studio.entries.get_mut(&ticket).expect("asked");
        entry.order = None;
        entry.figure.picture = Some(shown(&mut textures, &images.add(Image::default())));
    }
    studio.frame += A_WHILE + 1;
    studio.queue.clear();
    studio.forget(&mut textures);
    assert_eq!(studio.entries.len(), KEPT);
    assert!(studio.figure(sitters[8].ticket).is_none());
    assert!(studio.figure(sitters[9].ticket).is_some());
}
