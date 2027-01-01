//! The rock on steep ground (#2163). The ground is a field of heights, two
//! metres from point to point: a cliff of it is a smooth slope with a picture
//! of rock on it. This lays the rock itself over it: the beds the land is made
//! of, hard ones jutting and soft ones eaten back, broken into blocks, what
//! grows on level ground growing on their ledges; and at the foot, and on
//! loose slopes, the stones that came down.
//!
//! **Drawn only.** Nobody stands on ground so steep, and what flies or falls
//! meets the ground under the rock, a metre behind it at most: the collider,
//! the heightmap, the siting, the grass and every question about the ground
//! are as they were. It keeps off what is built, if it is larger than
//! [`cfg::BUILT_M`], and off gateways, paths and the mouths of tunnels.
//!
//! **From the record alone.** The terrain's seed, its heights and its paint
//! say where a bed lies and which block juts, and no field was added for it:
//! everybody in a world sees the same cliff, and every world saved before has
//! them. Only ground its rules paint in the steep layer takes any, so a dune
//! or a snowfield stays what it is. None in Berlin, whose slopes are banks and
//! cuttings.
//!
//! **Its look is the ground's**, the very material handle: the land's own
//! rock, the damp shore, the rain and the snow lie on it as they lie on the
//! ground ([`mesh`] says how the shader tells it apart).
//!
//! **The work.** A survey of the land ([`Land::survey`]) is made on a thread
//! of its own, or between the frames where there is none, when the ground,
//! its paint or what stands on it moves, and says
//! which squares of [`cfg::CHUNK_M`] have rock in them, each with a mark of
//! all it is made from. Those near the eye are laid, a few at a time, the
//! nearest first: their beds cut into blocks and with their stones up to the
//! first of [`cfg::REACH`], their beds alone up to the second.
//! Beyond, the painted beds do. Where an edit moves the ground, only the
//! squares whose mark moved are laid again.

mod beds;
mod land;
mod mesh;
mod rubble;
mod skin;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::tasks::futures_lite::future::{block_on, poll_once};
use bevy::tasks::{AsyncComputeTaskPool, Task};

use crate::camera::IsWorldCamera;
use crate::config::terrain::crags as cfg;
use crate::ground_cover::{CoverMask, GroundCover};
use crate::pace::{Hurry, Pace};
use crate::pds::RoomRecord;
use crate::state::LiveRoomRecord;

use super::{FinishedHeightMap, OutgoingTerrain, SplatMaterialHandle, TerrainMesh};
use land::Land;
use mesh::Rock;

/// A square of rock, a child of the terrain it lies on.
#[derive(Component)]
pub(super) struct Crag;

/// How finely a square is laid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    /// Cut into its blocks, with its stones.
    Near,
    /// Its beds alone.
    Plain,
}

/// A square that stands.
struct Piece {
    form: Form,
    mark: u64,
    /// `None` of one that has nothing to show in this form.
    entity: Option<Entity>,
}

/// A square being made.
struct Making {
    at: IVec2,
    form: Form,
    mark: u64,
    work: Work,
}

/// Where the work on a square is done.
enum Work {
    /// On a thread of its own.
    Away(Task<Option<Mesh>>),
    /// Here, a little a frame: a browser has no thread to spare.
    Here(Mason),
}

impl Work {
    fn begin(land: &Arc<Land>, at: IVec2, form: Form) -> Self {
        let mason = Mason::new(land, at, form);
        if cfg!(target_arch = "wasm32") {
            return Self::Here(mason);
        }
        let land = land.clone();
        Self::Away(AsyncComputeTaskPool::get().spawn(async move {
            let half = land.half;
            mason.finish(&land).mesh(half)
        }))
    }

    /// What it made, once it is done; `until` when it may be worked on here.
    fn done(&mut self, land: &Land, until: Instant) -> Option<Option<Mesh>> {
        match self {
            Self::Away(task) => block_on(poll_once(task)),
            Self::Here(mason) => {
                while Instant::now() < until {
                    if !mason.work(land) {
                        return Some(std::mem::take(&mut mason.rock).mesh(land.half));
                    }
                }
                None
            }
        }
    }
}

/// The rock that stands and what it was made from. All of it belongs to one
/// terrain: another one begins it anew, whatever was under way.
#[derive(Resource, Default)]
pub struct Crags {
    /// The terrain it lies on.
    terrain: Option<Entity>,
    /// `None` of a land that has no rock, and until it has been looked at.
    land: Option<Arc<Land>>,
    survey: Option<Task<Land>>,
    /// Something moved since the last survey began.
    stale: bool,
    /// What the last survey saw: what is built, by which drawing of the
    /// ground's cover, and the rules the ground is painted by.
    built: Option<Arc<CoverMask>>,
    revision: u32,
    rules: String,
    pieces: HashMap<IVec2, Piece>,
    making: Vec<Making>,
    /// Whether all that is to stand does.
    done: bool,
}

impl Crags {
    /// Whether all stands that is known to belong there.
    pub(crate) fn stand(&self) -> bool {
        !self.stale && self.survey.is_none() && self.done
    }

    /// Whether rock is still to come or to go: the drawing tool waits for it.
    /// Until the ground's cover has been drawn nobody knows what is built.
    pub fn pending(&self) -> bool {
        !self.stand() || self.revision == 0
    }
}

/// The same for the game and the drawing tool. It waits for the ground and
/// the record by itself.
pub(super) fn register(app: &mut App) {
    app.init_resource::<Crags>().add_systems(
        Update,
        (survey, lay)
            .chain()
            .after(super::heightmap::spawn_terrain_mesh)
            .after(crate::ground_cover::sync_ground_height)
            .run_if(resource_exists::<Assets<Mesh>>),
    );
}

/// Whether the land of `record` may have rock: none of a square of Berlin,
/// which has banks and cuttings and no cliffs, and none whose points lie too
/// close or too far apart.
fn has_rock(record: &RoomRecord, heightmap: &FinishedHeightMap) -> bool {
    let cell = heightmap.0.scale();
    record.geo_source.is_none() && (cfg::CELL_M.0..=cfg::CELL_M.1).contains(&cell)
}

/// Look at the land again when the ground, its paint or what stands on it has
/// moved.
fn survey(
    mut crags: ResMut<Crags>,
    record: Option<Res<LiveRoomRecord>>,
    heightmap: Option<Res<FinishedHeightMap>>,
    cover: Option<Res<GroundCover>>,
    terrain: Query<Entity, (With<TerrainMesh>, Without<OutgoingTerrain>)>,
) {
    let (Some(record), Some(heightmap), Some(cover), Ok(terrain)) =
        (record, heightmap, cover, terrain.single())
    else {
        // The world is going: what stands goes with its ground.
        if crags.terrain.is_some() {
            *crags = Crags::default();
        }
        return;
    };
    let crags = &mut *crags;
    if crags.terrain != Some(terrain) {
        // Another ground: the last one takes its rock with it, and nothing
        // that was being found out about it is true here.
        *crags = Crags {
            terrain: Some(terrain),
            stale: true,
            ..default()
        };
    }
    if record.is_changed() || crags.rules.is_empty() {
        let rules = super::splat::record_splat_mapper(Some(&record.0)).rules;
        let rules = format!("{rules:?}");
        crags.stale |= rules != crags.rules;
        crags.rules = rules;
    }
    crags.stale |= heightmap.is_changed();
    // What is built. Until the cover has been drawn nobody can say, and the
    // ground counts as open: what is built on a cliff is soon cut free, and a
    // cliff one walks up to is never bare. Where somebody has just shaped the
    // ground, what is built stands where it did.
    let shaped = |built: &Arc<CoverMask>| cover.revision == 0 && cover.mask.lies_as(built);
    if crags.revision != cover.revision || crags.built.is_none() {
        crags.revision = cover.revision;
        let same = |built: &Arc<CoverMask>| **built == cover.built;
        if !crags.built.as_ref().is_some_and(|b| shaped(b) || same(b)) {
            crags.built = Some(Arc::new(cover.built.clone()));
            crags.stale = true;
        }
    }
    if !has_rock(&record.0, &heightmap) {
        (crags.land, crags.survey) = (None, None);
        (crags.stale, crags.done) = (false, true);
        return;
    }
    if crags.survey.is_none()
        && crags.stale
        && let Some(built) = crags.built.clone()
    {
        crags.stale = false;
        let hm = heightmap.0.clone();
        let tunnels = heightmap.tunnels_to_keep();
        let mapper = super::splat::record_splat_mapper(Some(&record.0));
        let config = crate::pds::find_terrain_config(&record.0);
        let seed = config.map_or(0, |t| (t.seed ^ (t.seed >> 32)) as u32) ^ 0xC4A6;
        crags.survey = Some(AsyncComputeTaskPool::get().spawn(async move {
            let mut pace = Pace::gently(&Hurry::default());
            Land::survey(&hm, mapper, built, tunnels.as_ref(), seed, &mut pace).await
        }));
    }
    let landed = crags
        .survey
        .as_mut()
        .and_then(|task| block_on(poll_once(task)));
    if let Some(land) = landed {
        crags.survey = None;
        crags.land = Some(Arc::new(land));
        crags.done = false;
    }
}

/// Lay the squares near the eye, and take away those it has left behind.
#[allow(clippy::too_many_arguments)]
fn lay(
    mut commands: Commands,
    mut crags: ResMut<Crags>,
    material: Option<Res<SplatMaterialHandle>>,
    camera: Query<&GlobalTransform, IsWorldCamera>,
    standing: Query<Entity, With<Crag>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let crags = &mut *crags;
    let gone = |commands: &mut Commands, piece: Option<Piece>| {
        if let Some(entity) = piece.and_then(|piece| piece.entity) {
            commands.entity(entity).try_despawn();
        }
    };
    let (Some(terrain), Some(land)) = (crags.terrain, crags.land.clone()) else {
        crags.making.clear();
        for (_, piece) in crags.pieces.drain() {
            gone(&mut commands, Some(piece));
        }
        return;
    };
    let (Some(material), Some(eye)) = (material, camera.iter().next()) else {
        return;
    };
    if material.is_changed() {
        for entity in &standing {
            commands
                .entity(entity)
                .try_insert(MeshMaterial3d(material.0.clone()));
        }
    }
    let eye = eye.translation().xz();

    // What was being made and has landed.
    let until = Instant::now() + cfg::A_FRAME;
    for mut making in std::mem::take(&mut crags.making) {
        let Some(mesh) = making.work.done(&land, until) else {
            crags.making.push(making);
            continue;
        };
        let entity = mesh.map(|mesh| {
            let entity = commands
                .spawn((
                    Crag,
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(material.0.clone()),
                    ChildOf(terrain),
                ))
                .id();
            if making.form == Form::Plain {
                commands.entity(entity).insert(NotShadowCaster);
            }
            entity
        });
        let (form, mark) = (making.form, making.mark);
        let last = crags.pieces.insert(making.at, Piece { form, mark, entity });
        gone(&mut commands, last);
    }

    // What should stand, the nearest first.
    let mut wanted: Vec<(f32, IVec2, Form, u64)> = Vec::new();
    let reach = Vec2::splat(cfg::REACH.1 * cfg::HYSTERESIS);
    let square = |at: Vec2| (at / cfg::CHUNK_M).floor().as_ivec2();
    let (from, to) = (square(eye - reach), square(eye + reach));
    let near = (from.y..=to.y).flat_map(|z| (from.x..=to.x).map(move |x| IVec2::new(x, z)));
    for at in near {
        let Some(&mark) = land.pieces.get(&at) else {
            continue;
        };
        let lo = at.as_vec2() * cfg::CHUNK_M;
        let far = eye.distance(eye.clamp(lo, lo + cfg::CHUNK_M));
        let standing = crags.pieces.get(&at);
        let keeps = |form| {
            if standing.is_some_and(|piece| piece.form == form) {
                cfg::HYSTERESIS
            } else {
                1.0
            }
        };
        let form = if far < cfg::REACH.0 * keeps(Form::Near) {
            Form::Near
        } else if far < cfg::REACH.1 * keeps(Form::Plain)
            || (far < cfg::REACH.1 && standing.is_some())
        {
            Form::Plain
        } else {
            continue;
        };
        wanted.push((far, at, form, mark));
    }
    let missing = |crags: &Crags, at: IVec2, form: Form, mark: u64| {
        !crags
            .pieces
            .get(&at)
            .is_some_and(|piece| piece.form == form && piece.mark == mark)
    };
    let left: Vec<IVec2> = crags
        .pieces
        .keys()
        .copied()
        .filter(|at| !wanted.iter().any(|(_, wanted, ..)| wanted == at))
        .collect();
    for at in left {
        gone(&mut commands, crags.pieces.remove(&at));
    }
    wanted.retain(|&(_, at, form, mark)| missing(crags, at, form, mark));
    crags.done = wanted.is_empty();
    // Nobody waits any more for one that is no longer wanted so.
    crags.making.retain(|making| {
        wanted
            .iter()
            .any(|&(_, at, form, mark)| (making.at, making.form, making.mark) == (at, form, mark))
    });
    wanted.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, at, form, mark) in wanted {
        if crags.making.len() >= cfg::AT_ONCE {
            break;
        }
        if crags.making.iter().any(|making| making.at == at) {
            continue;
        }
        let work = Work::begin(&land, at, form);
        crags.making.push(Making {
            at,
            form,
            mark,
            work,
        });
    }
}

/// A square as it is made, a row at a time.
struct Mason {
    at: IVec2,
    form: Form,
    /// The metres between its points, and how many steps to its side.
    step: f32,
    steps: usize,
    row: usize,
    rock: Rock,
}

/// The places to a side of a square that a stone may lie in.
const STONES: usize = (cfg::CHUNK_M / cfg::STONE_M) as usize;

impl Mason {
    fn new(land: &Land, at: IVec2, form: Form) -> Self {
        // About the ground's own points, and a whole number to the side.
        let steps = (cfg::CHUNK_M / land.cell().clamp(0.5, 4.0)).round();
        Self {
            at,
            form,
            step: cfg::CHUNK_M / steps,
            steps: steps as usize,
            row: 0,
            rock: Rock::up_to(match form {
                Form::Near => cfg::MOST.0,
                Form::Plain => cfg::MOST.1,
            }),
        }
    }

    /// Make one row more; `false` when there is none.
    fn work(&mut self, land: &Land) -> bool {
        let row = self.row;
        let first =
            |to_a_side: usize, row: usize| self.at * to_a_side as i32 + IVec2::Y * row as i32;
        if row < self.steps {
            let first = first(self.steps, row);
            skin::lay_row(
                land,
                first,
                self.steps + 1,
                self.step,
                self.form,
                &mut self.rock,
            );
        } else if self.form == Form::Near && row - self.steps < STONES {
            let first = first(STONES, row - self.steps);
            let step = cfg::CHUNK_M / STONES as f32;
            rubble::lay_row(land, first, STONES, step, &mut self.rock);
        } else {
            return false;
        }
        self.row += 1;
        true
    }

    /// Make all of it.
    fn finish(mut self, land: &Land) -> Rock {
        while self.work(land) {}
        self.rock
    }
}
