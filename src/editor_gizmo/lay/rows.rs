//! What can be laid along a line (#2084), and laying it into a world: the
//! half of the tool that knows no pointer and no window, so a person's
//! clicks ([`super`]) and an agent's `lay` go through the same functions.
//!
//! Two kinds of line come out of one gesture. A **path** is paint on the
//! ground, one more of the terrain's `paths.lines` (#1779). A **row** - a
//! fence, a hedge, trees, lamps - is one instance set that remembers its
//! line ([`crate::pds::line`]). Both are one thing whose points can be
//! moved, and taken away as one.

use bevy::prelude::*;
use bevy_symbios_texture::foliage::FoliageConfig;
use bevy_symbios_texture::unlisted::Unlisted;

use crate::pds::drawn_texture;
use crate::pds::instances::{InstanceSolid, room_copies};
use crate::pds::line::{self, LaidLine, LineStyle};
use crate::pds::{
    Fp, Fp2, Fp3, Fp4, Generator, GeneratorKind, Placement, RoomRecord, SovereignMaterialSettings,
    SovereignPathsConfig, SovereignTerrainConfig, SovereignTextureConfig, TransformData, limits,
};
use crate::ui::room::caps::Cap;

/// What a group of pieces is called on the panel, in the order it shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Group {
    Fence,
    Hedge,
    Trees,
    Lamps,
}

impl Group {
    pub(crate) const ALL: [Group; 4] = [Group::Fence, Group::Hedge, Group::Trees, Group::Lamps];

    pub(crate) fn word(self) -> &'static str {
        match self {
            Group::Fence => "Fence",
            Group::Hedge => "Hedge",
            Group::Trees => "Trees",
            Group::Lamps => "Lamps",
        }
    }
}

/// Where a piece's item comes from.
#[derive(Clone, Copy)]
enum Item {
    Catalogue(&'static str),
    /// One of the plain panels made for this ([`wooden_fence`]): most of the
    /// Catalogue's fences are a single piece with something on it - a
    /// bird house, a skull - that nobody wants every three metres.
    Own(fn() -> Generator),
}

/// One thing the panel offers to lay.
#[derive(Clone, Copy)]
pub(crate) struct Piece {
    pub(crate) group: Group,
    /// What an agent calls it, and the item's name in a world.
    pub(crate) slug: &'static str,
    pub(crate) name: &'static str,
    item: Item,
    /// How far apart they stand; how long one is, for a joined piece (m).
    pub(crate) every: f32,
    pub(crate) style: LineStyle,
    solid: fn() -> InstanceSolid,
}

fn a_box() -> InstanceSolid {
    InstanceSolid::Box
}

fn a_trunk() -> InstanceSolid {
    InstanceSolid::Trunk
}

const fn fence(slug: &'static str, name: &'static str, item: Item, every: f32) -> Piece {
    Piece {
        group: Group::Fence,
        slug,
        name,
        item,
        every,
        style: LineStyle::Joined,
        solid: a_box,
    }
}

const fn trees(slug: &'static str, name: &'static str, every: f32) -> Piece {
    Piece {
        group: Group::Trees,
        slug,
        name,
        item: Item::Catalogue(slug),
        every,
        style: LineStyle::Loose,
        solid: a_trunk,
    }
}

const fn lamps(slug: &'static str, name: &'static str) -> Piece {
    Piece {
        group: Group::Lamps,
        slug,
        name,
        item: Item::Catalogue(slug),
        every: 8.0,
        style: LineStyle::Spaced,
        solid: a_box,
    }
}

/// What the panel offers: the first of each group is the one it starts with.
pub(crate) const PIECES: &[Piece] = &[
    fence(
        "wooden_fence",
        "Wooden fence",
        Item::Own(wooden_fence),
        PANEL_M,
    ),
    fence(
        "iron_fence",
        "Iron fence",
        Item::Catalogue("iron_fence"),
        0.0,
    ),
    fence(
        "bamboo_fence",
        "Bamboo fence",
        Item::Catalogue("bamboo_fence"),
        0.0,
    ),
    Piece {
        group: Group::Hedge,
        slug: "garden_hedge",
        name: "Garden hedge",
        item: Item::Own(garden_hedge),
        every: HEDGE_M,
        style: LineStyle::Joined,
        solid: a_box,
    },
    trees("lsys_young_oak", "Young oaks", 9.0),
    trees("lsys_oak", "Old oaks", 16.0),
    trees("lsys_bush", "Bushes", 2.5),
    lamps("street_lamp", "Street lamps"),
    lamps("gas_lamp", "Gas lamps"),
    lamps("stone_lantern", "Stone lanterns"),
];

/// The first piece of `group`.
pub(crate) fn first_of(group: Group) -> usize {
    PIECES
        .iter()
        .position(|piece| piece.group == group)
        .unwrap_or(0)
}

/// One panel of the wooden fence (m).
const PANEL_M: f32 = 2.4;
/// One bush of the hedge (m).
const HEDGE_M: f32 = 2.0;

/// An item written as its record, for the two that are made here.
fn written(json: serde_json::Value) -> Generator {
    serde_json::from_value(json).unwrap_or_else(|error| {
        // Never: `the_plain_panels_are_what_they_say` reads them both.
        error!("a line's own piece does not read: {error}");
        Generator::default_cuboid()
    })
}

/// A plain picket fence of unpainted wood, [`PANEL_M`] long: pickets at one
/// even pitch across the joint, so panels laid end to end show none, and
/// their feet well under the ground, so a slope shows no gap.
fn wooden_fence() -> Generator {
    let wood = |light: f32| {
        let c = |v: f32| (v * light * 10_000.0) as i64;
        serde_json::json!({
            "base_color": [c(0.36), c(0.25), c(0.15)],
            "roughness": 9_000,
        })
    };
    let cuboid = |size: [f32; 3], at: [f32; 3], light: f32| {
        let w = |v: [f32; 3]| v.map(|v| (v * 10_000.0).round() as i64);
        serde_json::json!({
            "$type": "network.symbios.gen.cuboid",
            "size": w(size),
            "solid": true,
            "material": wood(light),
            "transform": { "translation": w(at) },
        })
    };
    const PICKETS: usize = 10;
    let pitch = PANEL_M / PICKETS as f32;
    let mut parts: Vec<serde_json::Value> = Vec::new();
    // The lower rail is the root, so it carries the rest.
    let low = 0.35;
    parts.push(cuboid([PANEL_M, 0.09, 0.05], [0.0, 0.5, 0.0], 0.8));
    for n in 0..PICKETS {
        let x = (n as f32 + 0.5) * pitch - PANEL_M / 2.0;
        let post = n == PICKETS / 2;
        let (top, wide, thick) = if post {
            (1.18, 0.12, 0.12)
        } else {
            (1.0, 0.11, 0.03)
        };
        let tall = top + 0.6;
        let z = if post { 0.06 } else { -0.04 };
        // Every other picket a shade darker, as weathered boards are.
        let light = if post {
            0.7
        } else {
            [1.0, 0.9, 1.08, 0.95][n % 4]
        };
        parts.push(cuboid(
            [wide, tall, thick],
            [x, top - tall / 2.0 - low, z],
            light,
        ));
    }
    let mut root = cuboid([PANEL_M, 0.09, 0.05], [0.0, low, 0.0], 0.8);
    root["children"] = parts.into();
    written(root)
}

/// A clipped green hedge, [`HEDGE_M`] long and as tall as a fence: three
/// soft mounds that run a little into the next one's.
fn garden_hedge() -> Generator {
    let mound = |x: f32, r: [f32; 3]| {
        let w = |v: [f32; 3]| v.map(|v| (v * 10_000.0).round() as i64);
        serde_json::json!({
            "shape": { "$type": "network.symbios.blob.ellipsoid" },
            "position": w([x, r[1] - 0.35, 0.0]),
            "rotation": [0, 0, 0, 10_000],
            "radii": w(r),
            "subtract": false,
            "blend": 3_000,
        })
    };
    let mut leaves = SovereignMaterialSettings {
        roughness: Fp(0.9),
        uv_scale: Fp(1.2),
        texture: SovereignTextureConfig::drawn(&Unlisted::Foliage(FoliageConfig::default())),
        ..Default::default()
    };
    drawn_texture::dress(&mut leaves);
    written(serde_json::json!({
        "$type": "network.symbios.gen.blob_group",
        "resolution": 28,
        "solid": true,
        "material": leaves,
        "elements": [
            mound(-0.62, [0.62, 0.84, 0.46]),
            mound(0.0, [0.66, 0.88, 0.5]),
            mound(0.62, [0.62, 0.83, 0.47]),
        ],
    }))
}

/// Something to lay in a row.
#[derive(Clone)]
pub(crate) struct Row {
    /// The item's name in the world, or the one it is given.
    pub(crate) name: String,
    /// The item, or `None` for one the world holds under `name`.
    pub(crate) item: Option<Generator>,
    pub(crate) every: f32,
    pub(crate) style: LineStyle,
    pub(crate) solid: InstanceSolid,
}

impl Row {
    /// The row of `piece`, for the world of `did`.
    pub(crate) fn of(piece: &Piece, did: &str) -> Option<Self> {
        let item = match piece.item {
            Item::Catalogue(slug) => crate::catalogue::by_slug(slug)?.build(did),
            Item::Own(make) => make(),
        };
        let every = if piece.every > 0.0 {
            piece.every
        } else {
            long(&item).unwrap_or(3.0)
        };
        Some(Self {
            name: piece.slug.to_string(),
            item: Some(item),
            every,
            style: piece.style,
            solid: (piece.solid)(),
        })
    }

    /// A row of any item, `wide` metres across: one beside the next with
    /// half its width between.
    pub(crate) fn of_item(name: &str, item: Option<Generator>, wide: f32) -> Self {
        Self {
            name: name.to_string(),
            item,
            every: (wide * 1.5).clamp(0.5, 60.0),
            style: LineStyle::Spaced,
            solid: InstanceSolid::Box,
        }
    }
}

/// How long `item` is from its left to its right (m).
pub(crate) fn long(item: &Generator) -> Option<f32> {
    crate::catalogue::items::measure::tree_bounds(item)
        .map(|bounds| bounds.size().x)
        .filter(|long| *long > 0.05)
}

/// Whether `item` can be laid many times over: what works by being the only
/// one of itself - a course's gate, a thing to find - cannot, nor can what
/// is no thing at all.
fn lays(item: &Generator) -> Result<(), String> {
    if crate::play::check::holds_a_course_gate(item)
        || crate::catalogue::items::play::keeps_its_own_item(item)
    {
        return Err("Play pieces are set out one at a time.".into());
    }
    if matches!(
        item.kind,
        GeneratorKind::Terrain(_) | GeneratorKind::Water { .. } | GeneratorKind::RoadNetwork(_)
    ) {
        return Err("That cannot be laid along a line.".into());
    }
    Ok(())
}

/// The middle of the box round `points`: where a row is taken hold of.
fn middle(points: &[Vec2]) -> Vec2 {
    let (min, max) = points
        .iter()
        .fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(min, max), p| {
            (min.min(*p), max.max(*p))
        });
    (min + max) / 2.0
}

const TOO_SHORT: &str = "A line needs two different points.";

/// Lay `row` along `points` (world XZ) as one placement. Its index, or why
/// it could not be laid; a refused row leaves the record as it was.
pub(crate) fn add_row(
    record: &mut RoomRecord,
    row: &Row,
    points: &[Vec2],
) -> Result<usize, String> {
    if points.len() < 2 || !points.iter().all(|p| p.is_finite()) {
        return Err(TOO_SHORT.into());
    }
    if Cap::Placements.is_full(record.placements.len()) {
        return Err(Cap::Placements.full_reason());
    }
    let centre = middle(points);
    let mut laid = LaidLine {
        points: points
            .iter()
            .map(|p| Fp2((*p - centre).to_array()))
            .collect(),
        every: Fp(row.every),
        style: row.style,
    };
    laid.sanitize();
    let copies = laid.copies();
    if copies.is_empty() {
        return Err(TOO_SHORT.into());
    }
    if room_copies(record) + copies.len() > limits::MAX_ROOM_INSTANCE_COPIES {
        return Err("This world holds as many things in rows as it can.".into());
    }
    let key = match &row.item {
        None => {
            let held = record
                .generators
                .get(&row.name)
                .ok_or_else(|| format!("this world has no {}", row.name))?;
            lays(held)?;
            row.name.clone()
        }
        Some(item) => {
            lays(item)?;
            let mut item = item.clone();
            let key = crate::ui::inventory::choose_room_generator_key(
                &record.generators,
                &row.name,
                &mut item,
            );
            if !record.generators.contains_key(&key) {
                if Cap::Generators.is_full(record.generators.len()) {
                    return Err(Cap::Generators.full_reason());
                }
                record.generators.insert(key.clone(), item);
            }
            key
        }
    };
    record.placements.push(Placement::Instances {
        generator_ref: key,
        transform: TransformData {
            translation: Fp3([centre.x, 0.0, centre.y]),
            rotation: Fp4([0.0, 0.0, 0.0, 1.0]),
            scale: Fp3([1.0; 3]),
        },
        snap_to_terrain: true,
        solid: row.solid.clone(),
        variants: Vec::new(),
        copies,
        line: Some(laid),
    });
    Ok(record.placements.len() - 1)
}

/// The world's terrain, the one every peer draws
/// ([`crate::pds::find_terrain_config`]), to be changed.
pub(crate) fn terrain_mut(record: &mut RoomRecord) -> Option<&mut SovereignTerrainConfig> {
    let key = record
        .generators
        .iter()
        .filter(|(_, item)| matches!(item.kind, GeneratorKind::Terrain(_)))
        .map(|(key, _)| key)
        .min()?
        .clone();
    match &mut record.generators.get_mut(&key)?.kind {
        GeneratorKind::Terrain(cfg) => Some(cfg),
        _ => None,
    }
}

/// Its paths.
fn paths_mut(record: &mut RoomRecord) -> Option<&mut SovereignPathsConfig> {
    terrain_mut(record).map(|cfg| &mut cfg.paths)
}

/// The world's painted paths.
pub(crate) fn paths(record: &RoomRecord) -> Option<&SovereignPathsConfig> {
    crate::pds::find_terrain_config(record).map(|cfg| &cfg.paths)
}

fn run_of(points: &[Fp2]) -> f32 {
    let points: Vec<[f32; 2]> = points.iter().map(|p| p.0).collect();
    line::length(&points)
}

/// Why `points` more, `metres` long, cannot be painted beside `paths`.
fn path_refusal(
    paths: &SovereignPathsConfig,
    but: Option<usize>,
    points: &[Fp2],
) -> Option<String> {
    let others = || {
        paths
            .lines
            .iter()
            .enumerate()
            .filter(move |(i, _)| Some(*i) != but)
            .map(|(_, line)| line)
    };
    let full = others().count() >= limits::MAX_PATH_LINES
        || others().map(Vec::len).sum::<usize>() + points.len() > limits::MAX_PATH_POINTS
        || others().map(|line| run_of(line)).sum::<f32>() + run_of(points)
            > limits::MAX_PATH_LENGTH;
    full.then(|| "This world has as many paths as its ground can show.".to_string())
}

/// Paint a path through `points` on the ground. Its number among the
/// world's paths.
pub(crate) fn add_path(record: &mut RoomRecord, points: &[Vec2]) -> Result<usize, String> {
    if points.len() < 2 || !points.iter().all(|p| p.is_finite()) {
        return Err(TOO_SHORT.into());
    }
    let laid: Vec<Fp2> = points.iter().map(|p| Fp2(p.to_array())).collect();
    if run_of(&laid) < 0.05 {
        return Err(TOO_SHORT.into());
    }
    let paths = paths_mut(record).ok_or("This world has no ground to paint a path on.")?;
    if let Some(why) = path_refusal(paths, None, &laid) {
        return Err(why);
    }
    paths.lines.push(laid);
    Ok(paths.lines.len() - 1)
}

/// Move a path's points.
pub(crate) fn set_path(
    record: &mut RoomRecord,
    index: usize,
    points: &[Vec2],
) -> Result<(), String> {
    let laid: Vec<Fp2> = points.iter().map(|p| Fp2(p.to_array())).collect();
    if run_of(&laid) < 0.05 {
        return Err(TOO_SHORT.into());
    }
    let paths = paths_mut(record).ok_or(GONE)?;
    if let Some(why) = path_refusal(paths, Some(index), &laid) {
        return Err(why);
    }
    *paths.lines.get_mut(index).ok_or(GONE)? = laid;
    Ok(())
}

/// Paint the world's paths with the ground's layer `layer`: all of them, as
/// the record has one paint for them.
pub(crate) fn paint_paths(record: &mut RoomRecord, layer: u8) -> Result<(), String> {
    paths_mut(record).ok_or(GONE)?.layer = layer.min(3);
    Ok(())
}

/// Take a path off the ground.
pub(crate) fn remove_path(record: &mut RoomRecord, index: usize) -> Result<(), String> {
    let paths = paths_mut(record).ok_or(GONE)?;
    if index >= paths.lines.len() {
        return Err(GONE.into());
    }
    paths.lines.remove(index);
    Ok(())
}

const GONE: &str = "That line is no longer there.";

/// The painted path nearest `at`, where `at` is on one.
pub(crate) fn path_at(record: &RoomRecord, at: Vec2) -> Option<usize> {
    let paths = paths(record)?;
    let reach = paths.width.0 / 2.0 + 0.3;
    paths
        .lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            let off = line
                .windows(2)
                .map(|run| line::off_the_way(at.to_array(), run[0].0, run[1].0))
                .fold(f32::INFINITY, f32::min);
            (i, off)
        })
        .filter(|(_, off)| *off <= reach)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

/// The most dots a path is given to be moved by: one the world routed has a
/// point every few steps.
const MAX_DOTS: usize = 24;

/// The points a path is taken hold of by, `off` as far as it takes to have
/// no more than [`MAX_DOTS`].
pub(crate) fn path_points(record: &RoomRecord, index: usize) -> Option<Vec<Vec2>> {
    let line = paths(record)?.lines.get(index)?;
    let all: Vec<[f32; 2]> = line.iter().map(|p| p.0).collect();
    let mut points = all.clone();
    let mut off = 0.25;
    while points.len() > MAX_DOTS {
        points = line::thinned(&all, off);
        off *= 1.6;
    }
    Some(points.into_iter().map(Vec2::from_array).collect())
}

/// Where the set's frame stands in the world.
fn frame(transform: &TransformData) -> Transform {
    Transform::from(transform).with_scale(Vec3::ONE)
}

/// The points of the row `index` in the world, or `None` where it is no
/// row that remembers its line.
pub(crate) fn row_points(record: &RoomRecord, index: usize) -> Option<Vec<Vec2>> {
    let Placement::Instances {
        transform,
        line: Some(line),
        ..
    } = record.placements.get(index)?
    else {
        return None;
    };
    let frame = frame(transform);
    Some(
        line.metres()
            .map(|[x, z]| (frame * Vec3::new(x, 0.0, z)).xz())
            .collect(),
    )
}

/// Lay the row `index` anew: through `points` (world XZ), and with its
/// things `every` metres apart, where given.
pub(crate) fn set_row(
    record: &mut RoomRecord,
    index: usize,
    points: Option<&[Vec2]>,
    every: Option<f32>,
) -> Result<(), String> {
    let others = room_copies(record);
    let Some(Placement::Instances {
        transform,
        line: Some(line),
        copies,
        variants,
        ..
    }) = record.placements.get_mut(index)
    else {
        return Err(GONE.into());
    };
    let mut next = line.clone();
    if let Some(points) = points {
        let back = frame(transform).compute_affine().inverse();
        next.points = points
            .iter()
            .map(|p| {
                Fp2(back
                    .transform_point3(Vec3::new(p.x, 0.0, p.y))
                    .xz()
                    .to_array())
            })
            .collect();
    }
    if let Some(every) = every {
        next.every = Fp(every);
    }
    next.sanitize();
    let mut laid = next.copies();
    if laid.is_empty() {
        return Err(TOO_SHORT.into());
    }
    if others - copies.len() + laid.len() > limits::MAX_ROOM_INSTANCE_COPIES {
        return Err("This world holds as many things in rows as it can.".into());
    }
    // A set with more than one look keeps showing them all, in turn.
    if variants.len() > 1 {
        for (n, copy) in laid.iter_mut().enumerate() {
            copy.variant = (n % variants.len()) as u32;
        }
    }
    *line = next;
    *copies = laid;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room() -> RoomRecord {
        RoomRecord::default_for_did("did:plc:rows")
    }

    fn xz(points: &[[f32; 2]]) -> Vec<Vec2> {
        points.iter().copied().map(Vec2::from_array).collect()
    }

    /// Everything the panel offers is there, lays, and keeps its look
    /// through a save.
    #[test]
    fn every_piece_lays_and_is_one_thing() {
        for piece in PIECES {
            let row = Row::of(piece, "did:plc:rows").expect(piece.slug);
            assert!(row.every > 0.3, "{}: {}", piece.slug, row.every);
            let mut record = room();
            let before = record.placements.len();
            let points = xz(&[[0.0, 0.0], [20.0, 0.0], [20.0, 14.0]]);
            let index = add_row(&mut record, &row, &points).expect(piece.slug);
            assert_eq!((index, record.placements.len()), (before, before + 1));
            crate::ui::room::settle_edit(&mut record);
            let held = row_points(&record, index).expect("it remembers its line");
            for (a, b) in held.iter().zip(&points) {
                assert!(a.distance(*b) < 1e-2, "{}: {a} for {b}", piece.slug);
            }
        }
    }

    /// The two panels made here are what they say: as long as the line
    /// takes them for, and standing on the ground.
    #[test]
    fn the_plain_panels_are_what_they_say() {
        for (made, every) in [(wooden_fence(), PANEL_M), (garden_hedge(), HEDGE_M)] {
            assert_ne!(
                serde_json::to_string(&made).ok(),
                serde_json::to_string(&Generator::default_cuboid()).ok(),
                "it reads"
            );
            let bounds = crate::catalogue::items::measure::tree_bounds(&made).expect("drawn");
            let long = bounds.size().x;
            assert!(
                (every - 0.05..every + 0.8).contains(&long),
                "{long} for {every}"
            );
            assert!(bounds.min.y < -0.2 && bounds.max.y > 0.9, "{bounds:?}");
        }
    }

    /// A moved point lays the row anew, wherever its frame has been moved
    /// to since.
    #[test]
    fn a_moved_point_lays_the_row_anew() {
        let mut record = room();
        let fence = Row::of(&PIECES[0], "did:plc:rows").expect("a fence");
        let index = add_row(&mut record, &fence, &xz(&[[0.0, 0.0], [12.0, 0.0]])).expect("laid");
        if let Placement::Instances { transform, .. } = &mut record.placements[index] {
            transform.translation.0[2] += 5.0;
            transform.rotation = Fp4(Quat::from_rotation_y(0.7).to_array());
        }
        let mut points = row_points(&record, index).expect("a row");
        points[1] = Vec2::new(30.0, 30.0);
        let before = room_copies(&record);
        set_row(&mut record, index, Some(&points), None).expect("moved");
        let after = row_points(&record, index).expect("still a row");
        assert!(after[1].distance(points[1]) < 1e-2 && after[0].distance(points[0]) < 1e-2);
        assert!(
            room_copies(&record) > before,
            "a longer fence has more panels"
        );
        assert!(set_row(&mut record, index, Some(&[Vec2::ZERO, Vec2::ZERO]), None).is_err());
        assert_eq!(
            row_points(&record, index),
            Some(after),
            "refused, it is as it was"
        );
    }

    /// A path is painted, found under a click, moved and taken away.
    #[test]
    fn a_path_is_laid_found_moved_and_taken_away() {
        let mut record = room();
        let had = paths(&record).expect("ground").lines.len();
        let far = xz(&[[300.0, 300.0], [320.0, 300.0]]);
        let index = add_path(&mut record, &far).expect("painted");
        assert_eq!(index, had);
        assert_eq!(path_at(&record, Vec2::new(310.0, 300.4)), Some(index));
        assert_eq!(path_at(&record, Vec2::new(310.0, 309.0)), None);
        set_path(&mut record, index, &xz(&[[300.0, 300.0], [300.0, 330.0]])).expect("moved");
        assert_eq!(path_at(&record, Vec2::new(300.0, 325.0)), Some(index));
        paint_paths(&mut record, 9).expect("painted");
        assert_eq!(paths(&record).expect("ground").layer, 3, "one of the four");
        remove_path(&mut record, index).expect("gone");
        assert_eq!(paths(&record).expect("ground").lines.len(), had);
        assert!(add_path(&mut record, &xz(&[[1.0, 1.0], [1.0, 1.0]])).is_err());
        while add_path(&mut record, &far).is_ok() {}
        assert!(paths(&record).expect("ground").lines.len() <= limits::MAX_PATH_LINES);
    }

    /// A gate is one gate: a row of them is refused and nothing is left.
    #[test]
    fn a_play_piece_is_not_laid_in_a_row() {
        let mut record = room();
        let gate = crate::catalogue::by_slug("play_gate_arch")
            .expect("a gate")
            .build("did:plc:rows");
        let items = record.generators.len();
        let row = Row::of_item("play_gate_arch", Some(gate), 4.0);
        assert!(add_row(&mut record, &row, &xz(&[[0.0, 0.0], [20.0, 0.0]])).is_err());
        assert_eq!(record.generators.len(), items);
    }
}
